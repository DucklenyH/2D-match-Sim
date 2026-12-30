// Local traffic control for round robots on a flat field. No dependencies, no
// state between calls, no random numbers. Geometry and driving only.
//
// steer(robot, want, others, options) -> { vx, vy }
//   Call once per robot per tick, after the router and before the motion step.
//   Use the same snapshot of positions and velocities for every robot of a tick.
//   robot   { id, side: 0|1, x, y, vx, vy, r, speed, acceleration, priority?, goal? }
//           vx, vy is the true current velocity. A higher priority goes first.
//           goal { x, y } is where the robot will stop. Pass it whenever known:
//           it decides who goes first and stops needless dodging near the goal.
//   want    { vx, vy } what the router asks for, static obstacles already avoided.
//   others  the other robots, same shape (the robot itself is skipped by id), plus
//           fixed: true   parked, docked or working in place; it will not move
//           ignore: true  this robot may touch it
//           want          optional { vx, vy }, what that robot's router last asked for.
//                         It sharpens the forecast of robots that just start or turn.
//   options { dt = 0.05, horizon = 1.2, margin = 0.2, clear?, symmetry = "mirror", tie = 0,
//             snap = false }
//           clear(x, y, r) is true when a circle there touches no wall or solid.
//           symmetry ("mirror" | "rotate") and tie (0 | 1) only settle exact ties:
//           the first says which way to pass something dead ahead, the second flips
//           who goes first when two robots are equal in everything but id.
//           snap: true returns want itself, without the limit below, when the way is
//           free. For engines that let a robot turn on the spot at speed; others
//           cannot foresee such turns, so expect more contact.
//   Returns the velocity for this step: as near to want as is safe, and never further
//   from the current velocity than acceleration * dt.
//
// assignSpots(robots, spots, previous?, cost?, options?) -> number[]
//   For each robot the index of its own spot, or -1 when it must queue.
//   previous  the last result, in the order of robots (missing or -1: none)
//   cost      (robot, spot, spotIndex) => number, lower is better, Infinity forbids.
//             The default is the distance in metres.
//   options   { gap = 0.1, stick = 1 }: free space between two robots at their
//             spots, and how much cheaper a new plan must be before a robot changes.
//
// queueSpot(robot, spot, options?) -> { x, y }
//   A waiting place near spot { x, y }, clear of a robot working there and of the
//   straight way out of it.
//   options   { exit?: {x, y}, r = robot.r, gap = 0.25, taken = [], clear?, previous?,
//               symmetry = "mirror" }
//             exit is a point the leaving robot drives to, r the working robot's
//             radius, taken a list of { x, y, r } to stay clear of (other queue
//             places, parked robots), previous the last answer (kept while valid).

const STEPS = 6;
const FRACTION = [0.07, 0.17, 0.3, 0.47, 0.7, 1];
const MAX_OTHERS = 32;
// Weights. Costs are in units of the robot's top speed: standing still when full
// speed is wanted costs about 1.
const TOUCH = 6;           // predicted contact
const DEEP = 7;            // more for a deeper one
const CLOSE = 1.6;         // predicted loss of the margin
const LATE = 0.65;          // discount for conflicts at the end of the horizon
const TRUST = 0.05;        // weight of late conflicts the other should solve
const TRUST_FROM = 1.5;    // when that starts and is complete, as multiples of the
const TRUST_TO = 1.7;      // time it takes to move aside by one radius
const PART = 7;           // getting out of an overlap
const SPREAD = 6.5;          // getting out of the margin
const ACROSS = 0.65;       // sideways speed
const OVER = 1.05;          // more speed than wanted
const WAIT = 0.1;          // waiting for a robot that moves off
const STUCK = 1;           // added when it stands still
const SMOOTH = 0.12;       // change of velocity
const TIME = new Float64Array(STEPS);
const EARLY = new Float64Array(STEPS);

// Candidate directions, as turns away from the wanted direction, smallest first.
const TURNS = [10, 20, 32, 46, 62, 80, 100, 130];
const COS = TURNS.map(a => Math.cos(a * Math.PI / 180));
const SIN = TURNS.map(a => Math.sin(a * Math.PI / 180));

// Working memory, reused by every call.
const near = new Array(MAX_OTHERS).fill(null);
const nearDistance = new Float64Array(MAX_OTHERS);
const startX = new Float64Array(MAX_OTHERS);     // place now, from our own
const startY = new Float64Array(MAX_OTHERS);
const reach = new Float64Array(MAX_OTHERS);      // sum of the radii
const room = new Float64Array(MAX_OTHERS);       // wanted free space
const yields = new Uint8Array(MAX_OTHERS);       // 1: the other should give way to us
const pathX = new Float64Array(MAX_OTHERS * STEPS);
const pathY = new Float64Array(MAX_OTHERS * STEPS);
const order = new Int32Array(MAX_OTHERS);        // which robot to check first
let count = 0;
let px = 0, py = 0, ux = 0, uy = 0, accel = 1, span = 1;
let patience1 = 0, patience2 = 1;
let blocker = -1;

// Much faster than Math.hypot, and lengths here are far from overflow.
function length(x, y) { return Math.sqrt(x * x + y * y); }

function later(a, b) {
  if (typeof a === "number" && typeof b === "number") return a > b;
  return String(a) > String(b);
}

// True when a goes before b. Every rule but the last is a plain length, so it does
// not change when the field is mirrored or turned.
function goesFirst(a, b, tie) {
  const pa = a.priority || 0, pb = b.priority || 0;
  if (pa !== pb) return pa > pb;
  const ga = a.goal, gb = b.goal;
  if (ga && gb) {
    // Whoever stands on the other's goal has to get out first.
    const space = a.r + b.r + 0.3;
    const aOnB = length(a.x - gb.x, a.y - gb.y) - space;
    const bOnA = length(b.x - ga.x, b.y - ga.y) - space;
    if ((aOnB < 0) !== (bOnA < 0)) return aOnB < 0;
    // The one closer to its goal goes first. Going first brings it closer still,
    // so the order holds from tick to tick.
    const gap = length(a.x - ga.x, a.y - ga.y) - length(b.x - gb.x, b.y - gb.y);
    if (Math.abs(gap) > 1e-6) return gap < 0;
  } else if (ga || gb) return !!ga;
  return later(b.id, a.id) !== !!tie;
}

// Worst predicted conflict for the velocity (vx, vy), as a cost. The robot changes
// speed at its real acceleration, so the path bends before it runs straight.
// limit is how far it can go before it stops at its goal. Gives up above budget.
function conflict(vx, vy, limit, budget) {
  const dx = vx - ux, dy = vy - uy;
  const ramp = length(dx, dy) / accel;
  let total = 0;
  blocker = -1;
  let worst = 0;
  for (let n = 0; n < count; n++) {
    const i = order[n];
    const R = reach[i], m = room[i], now = nearDistance[i];
    const wide = R + m;
    let x0 = startX[i], y0 = startY[i];
    let cost = 0;
    for (let k = 0, j = i * STEPS; k < STEPS; k++, j++) {
      const t = TIME[k];
      let mx, my;
      if (t < ramp) {
        const q = 0.5 * t * t / ramp;
        mx = ux * t + dx * q; my = uy * t + dy * q;
      } else {
        const q = 0.5 * ramp;
        mx = vx * t - dx * q; my = vy * t - dy * q;
      }
      if (limit < 1e8) {
        const far = mx * mx + my * my;
        if (far > limit * limit) { const s = limit / Math.sqrt(far); mx *= s; my *= s; }
      }
      const x1 = pathX[j] - mx, y1 = pathY[j] - my;
      const ex = x1 - x0, ey = y1 - y0;
      const ee = ex * ex + ey * ey;
      let s = ee > 1e-12 ? -(x0 * ex + y0 * ey) / ee : 0;
      s = s < 0 ? 0 : s > 1 ? 1 : s;
      const cx = x0 + ex * s, cy = y0 + ey * s;
      const dd = cx * cx + cy * cy;
      if (dd < wide * wide) {
        const d = Math.sqrt(dd);
        let c = CLOSE * (wide - d) / m;
        if (c > CLOSE) c = CLOSE;
        if (d < R) c += TOUCH + DEEP * (R - d) / R;
        c *= EARLY[k];
        if (yields[i]) {
          const p = (t - patience1) / (patience2 - patience1);
          c *= p <= 0 ? 1 : p >= 1 ? TRUST : 1 - (1 - TRUST) * p;
        }
        if (c > cost) { cost = c; if (total + cost > budget) return total + cost; }
      }
      if (k === 1 && now < R + m) {
        // Already too close: prefer whatever opens the gap soonest.
        const open = R + m - Math.sqrt(x1 * x1 + y1 * y1);
        if (open > 0) cost += (now < R ? PART : SPREAD) * open / (m + 0.1);
      }
      x0 = x1; y0 = y1;
    }
    if (cost > worst) { worst = cost; blocker = i; }
    total += cost;
    if (total > budget) return total;
  }
  return total;
}

// Cost of leaving the routed path towards a wall or solid element.
function walls(vx, vy, r, clear) {
  const dx = vx - ux, dy = vy - uy;
  const ramp = length(dx, dy) / accel;
  for (let k = 0; k < 3; k++) {
    const t = k === 0 ? 0.14 : k === 1 ? 0.32 : 0.6;
    let mx, my;
    if (t < ramp) {
      const q = 0.5 * t * t / ramp;
      mx = ux * t + dx * q; my = uy * t + dy * q;
    } else {
      mx = vx * t - dx * 0.5 * ramp; my = vy * t - dy * 0.5 * ramp;
    }
    if (!clear(px + mx, py + my, r)) return k === 0 ? 6 : k === 1 ? 3.5 : 1;
  }
  return 0;
}

// The part of the way from the current velocity to (vx, vy) that fits in one step.
function reachable(vx, vy, dt) {
  const dx = vx - ux, dy = vy - uy, change = Math.sqrt(dx * dx + dy * dy), most = accel * dt;
  if (change <= most) return { vx, vy };
  return { vx: ux + dx * most / change, vy: uy + dy * most / change };
}

export function steer(robot, want, others, options) {
  const dt = options && options.dt || 0.05;
  const horizon = options && options.horizon || 1.2;
  const margin = options && options.margin !== undefined ? Math.max(options.margin, 0.01) : 0.2;
  const tie = options && options.tie || 0;
  const snap = !!(options && options.snap);
  const top = robot.speed, goal = robot.goal;
  px = robot.x; py = robot.y; ux = robot.vx; uy = robot.vy;
  accel = robot.acceleration;
  let wx = want.vx, wy = want.vy;
  if (span !== horizon || TIME[0] === 0) {
    span = horizon;
    for (let k = 0; k < STEPS; k++) {
      TIME[k] = FRACTION[k] * horizon;
      EARLY[k] = 1.3 - LATE * FRACTION[k];
    }
  }

  // Keep the robots that could matter within the horizon, nearest first, so the
  // answer does not depend on the order of the list.
  count = 0;
  const myReach = Math.max(top, length(ux, uy)) * horizon;
  for (let n = 0; n < others.length; n++) {
    const o = others[n];
    if (o.ignore || o.id === robot.id || count === MAX_OTHERS) continue;
    const gx = o.x - px, gy = o.y - py;
    const d = Math.sqrt(gx * gx + gy * gy);
    const oReach = o.fixed ? 0 : Math.max(o.speed, length(o.vx, o.vy)) * horizon;
    if (d > robot.r + o.r + margin + myReach + oReach) continue;
    let i = count++;
    while (i > 0 && (nearDistance[i - 1] > d || nearDistance[i - 1] === d && later(near[i - 1].id, o.id))) {
      near[i] = near[i - 1]; nearDistance[i] = nearDistance[i - 1]; i--;
    }
    near[i] = o; nearDistance[i] = d;
  }
  if (count === 0) return snap ? { vx: wx, vy: wy } : reachable(wx, wy, dt);

  const toGoal = goal ? length(goal.x - px, goal.y - py) : 1e9;
  let holding = false;
  for (let i = 0; i < count; i++) {
    const o = near[i], R = robot.r + o.r;
    reach[i] = R; room[i] = margin; startX[i] = o.x - px; startY[i] = o.y - py;
    order[i] = i;
    yields[i] = !o.fixed && goesFirst(robot, o, tie) ? 1 : 0;
    if (goal) {
      const og = length(o.x - goal.x, o.y - goal.y);
      const pace = o.fixed ? 0 : length(o.vx, o.vy);
      if (og >= R && (o.fixed || pace < 0.3)) room[i] = Math.min(margin, Math.max(0.01, 0.6 * (og - R)));
      // Somebody is on our goal, or goes there first: come up and wait instead of
      // circling it.
      const taken = og < R - 1e-3 && (o.fixed || !yields[i] && pace < 0.5);
      const contested = !taken && !o.fixed && !yields[i] && o.goal &&
        length(o.goal.x - goal.x, o.goal.y - goal.y) < R - 1e-3;
      if (taken || contested) {
        const free = (taken ? nearDistance[i] : toGoal) - R - margin - 0.15;
        const most = free > 0 ? Math.sqrt(1.4 * accel * free) : 0;
        const w = length(wx, wy);
        if (w > most) { wx *= most / w; wy *= most / w; }
        holding = true;
      }
    }
    let ox = 0, oy = 0, ax = 0, ay = 0, ramp = 0, stop = 1e9;
    if (!o.fixed) {
      ox = o.vx; oy = o.vy;
      if (o.want && !yields[i]) { ax = o.want.vx - ox; ay = o.want.vy - oy; ramp = length(ax, ay) / o.acceleration; }
      if (o.goal) {
        const hx = o.goal.x - o.x, hy = o.goal.y - o.y, h = length(hx, hy);
        if (!o.want && !yields[i] && h > 0.2 && ox * ox + oy * oy < 0.25) {
          // It goes first but stands still: expect it to set off for its goal.
          const s = Math.min(o.speed, Math.sqrt(1.5 * o.acceleration * h));
          ax = hx / h * s - ox; ay = hy / h * s - oy; ramp = length(ax, ay) / o.acceleration;
        }
        const ex = ox + ax, ey = oy + ay;
        if (ex * hx + ey * hy > 0.9 * h * length(ex, ey)) stop = h;
      }
    }
    for (let k = 0, j = i * STEPS; k < STEPS; k++, j++) {
      const t = TIME[k];
      let mx, my;
      if (t < ramp) { const q = 0.5 * t * t / ramp; mx = ox * t + ax * q; my = oy * t + ay * q; }
      else { mx = (ox + ax) * t - ax * 0.5 * ramp; my = (oy + ay) * t - ay * 0.5 * ramp; }
      const far = mx * mx + my * my;
      if (far > stop * stop) { const s = stop / Math.sqrt(far); mx *= s; my *= s; }
      pathX[j] = o.x - px + mx; pathY[j] = o.y - py + my;
    }
  }
  const scale = Math.sqrt(2 * robot.r / accel);
  patience1 = TRUST_FROM * scale; patience2 = TRUST_TO * scale;

  const w = length(wx, wy);
  let limit = 1e9;
  if (goal && w > 1e-9 && wx * (goal.x - px) + wy * (goal.y - py) > 0.9 * w * toGoal) limit = toGoal;
  let best = conflict(wx, wy, limit, 1e9);
  if (best < 1e-9) return snap ? { vx: wx, vy: wy } : reachable(wx, wy, dt);

  // Waiting is fine while the other one is moving off. Something that stands still
  // has to be driven around.
  const b = near[blocker];
  for (let n = blocker; n > 0; n--) order[n] = order[n - 1];
  order[0] = blocker;
  const pace = b.fixed ? 0 : length(b.vx, b.vy) / (0.5 * top);
  const idle = holding ? 0 : WAIT + STUCK * (pace < 1 ? 1 - pace : 0);
  // Getting past something parked near the goal takes care, not speed.
  const quick = holding || pace > 0.2 ? top : Math.min(top, Math.max(w, 1));
  // Directions are measured from the wanted one, or from the nearest robot.
  let fx, fy;
  if (w > 1e-6) { fx = wx / w; fy = wy / w; }
  else if (nearDistance[blocker] > 1e-9) { fx = (px - b.x) / nearDistance[blocker]; fy = (py - b.y) / nearDistance[blocker]; }
  else { fx = robot.side ? -1 : 1; fy = 0; }
  // Which side to try first; it only matters when both cost the same. Prefer the
  // side the robot already moves to, then the side away from the blocker, then the goal.
  let hand = fx * uy - fy * ux;
  if (Math.abs(hand) < 1e-6) hand = fy * (b.x - px) - fx * (b.y - py);
  if (Math.abs(hand) < 1e-6 && goal) hand = fx * (goal.y - py) - fy * (goal.x - px);
  if (Math.abs(hand) < 1e-6) hand = options && options.symmetry === "rotate" || !robot.side ? 1 : -1;
  hand = hand > 0 ? 1 : -1;
  const clear = options && options.clear;
  let r = robot.r, solid = !!clear;
  if (solid && !clear(px, py, r)) { r *= 0.9; solid = clear(px, py, r); }

  let bx = wx, by = wy;
  best += SMOOTH * length(wx - ux, wy - uy) / top;
  // Rings: full speed, half speed; then slower along the path, stopping, backing off.
  for (let n = -2; n < TURNS.length * 2; n++) {
    for (let ring = 0; ring < 3; ring++) {
      const s = ring === 0 ? quick : ring === 1 ? 0.55 * quick : 0.25 * quick;
      let vx, vy, onPath = false;
      if (n === -2) {
        const q = ring === 0 ? 0.7 : ring === 1 ? 0.4 : 0;
        vx = wx * q; vy = wy * q; onPath = true;
      } else if (n === -1) { vx = -fx * s; vy = -fy * s; }
      else {
        const c = COS[n >> 1] * s, q = (n & 1 ? -hand : hand) * SIN[n >> 1] * s;
        vx = fx * c - fy * q; vy = fy * c + fx * q;
      }
      const along = vx * fx + vy * fy;
      const across = Math.abs(vx * fy - vy * fx);
      const size = length(vx, vy);
      let cost = (along < w ? w - along : OVER * (along - w)) + ACROSS * across + (size < w ? idle * (w - size) : 0);
      cost = (cost + SMOOTH * length(vx - ux, vy - uy)) / top;
      if (cost >= best - 1e-9) continue;
      cost += conflict(vx, vy, onPath ? limit : 1e9, best - cost);
      if (cost >= best - 1e-9) continue;
      if (solid && !onPath) {
        cost += walls(vx, vy, r, clear);
        if (cost >= best - 1e-9) continue;
      }
      best = cost; bx = vx; by = vy;
    }
  }
  return reachable(bx, by, dt);
}

export function assignSpots(robots, spots, previous, cost, options) {
  const gap = options && options.gap !== undefined ? options.gap : 0.1;
  const stick = options && options.stick !== undefined ? options.stick : 1;
  const n = robots.length;
  // Each robot's allowed spots, cheapest first. A robot rarely needs more than the
  // cheapest few, because each other robot can only block spots near its own.
  const plans = robots.map((robot, index) => {
    const list = [];
    for (let s = 0; s < spots.length; s++) {
      let c = cost ? cost(robot, spots[s], s) : Math.hypot(spots[s].x - robot.x, spots[s].y - robot.y);
      if (!(c < Infinity)) continue;
      if (previous && previous[index] === s) c -= stick;
      list.push({ s, c });
    }
    list.sort((a, b) => Math.abs(a.c - b.c) > 1e-9 ? a.c - b.c : a.s - b.s);
    const kept = list.slice(0, Math.max(16, 8 * n));
    const held = previous && list.find(entry => entry.s === previous[index]);
    if (held && !kept.includes(held)) kept.push(held);
    return { robot, index, list: kept };
  });
  plans.sort((a, b) => (b.robot.priority || 0) - (a.robot.priority || 0) || (later(a.robot.id, b.robot.id) ? 1 : -1));
  const chosen = new Array(n).fill(-1), answer = new Array(n).fill(-1);
  const floor = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) floor[i] = floor[i + 1] + (plans[i].list.length ? Math.min(plans[i].list[0].c, 1e6) : 1e6);
  let best = Infinity;
  const search = (i, sum) => {
    if (sum + floor[i] >= best - 1e-9) return;
    if (i === n) { best = sum; for (let k = 0; k < n; k++) answer[k] = chosen[k]; return; }
    const { robot, list } = plans[i];
    for (const { s, c } of list) {
      let free = true;
      for (let k = 0; k < i && free; k++) {
        if (chosen[k] < 0) continue;
        const o = spots[chosen[k]];
        free = chosen[k] !== s && Math.hypot(o.x - spots[s].x, o.y - spots[s].y) >= robot.r + plans[k].robot.r + gap - 1e-9;
      }
      if (!free) continue;
      chosen[i] = s;
      search(i + 1, sum + c);
    }
    chosen[i] = -1;
    // Queueing costs more than any spot, and most for the highest priority.
    search(i + 1, sum + 1e6 + 1e3 * (robot.priority || 0));
  };
  search(0, 0);
  const result = new Array(n).fill(-1);
  for (let k = 0; k < n; k++) result[plans[k].index] = answer[k];
  return result;
}

export function queueSpot(robot, spot, options = {}) {
  const { exit, r = robot.r, gap = 0.25, taken = [], clear, previous, symmetry } = options;
  const keep = r + robot.r + gap;
  let ex = 0, ey = 0, length = 0;
  if (exit) { ex = exit.x - spot.x; ey = exit.y - spot.y; length = Math.hypot(ex, ey); }
  const valid = (x, y, slack) => {
    const dx = x - spot.x, dy = y - spot.y;
    if (Math.hypot(dx, dy) < keep - slack) return false;
    if (length > 1e-9) {
      const s = Math.max(0, Math.min(1, (dx * ex + dy * ey) / (length * length)));
      if (Math.hypot(dx - ex * s, dy - ey * s) < keep - slack) return false;
    }
    for (const t of taken) if (Math.hypot(x - t.x, y - t.y) < robot.r + (t.r || robot.r) + 0.1 - slack) return false;
    return !clear || clear(x, y, robot.r);
  };
  if (previous && valid(previous.x, previous.y, 0.05)) return { x: previous.x, y: previous.y };
  // Rings around the spot, measured from the way out or from the robot.
  let fx = ex, fy = ey, f = length;
  if (f < 1e-9) { fx = robot.x - spot.x; fy = robot.y - spot.y; f = Math.hypot(fx, fy); }
  if (f < 1e-9) { fx = robot.side ? -1 : 1; fy = 0; f = 1; }
  fx /= f; fy /= f;
  const hand = symmetry === "rotate" || !robot.side ? 1 : -1;
  let best = Infinity, x = robot.x, y = robot.y;
  for (let ring = 0; ring < 6; ring++) {
    const d = keep + 0.02 + ring * 0.4;
    for (let k = 0; k < 24; k++) {
      const turn = ((k + 1) >> 1) * (k & 1 ? hand : -hand) * Math.PI / 12;
      const c = Math.cos(turn), s = Math.sin(turn);
      const qx = spot.x + (fx * c - fy * s) * d, qy = spot.y + (fy * c + fx * s) * d;
      const cost = Math.hypot(qx - robot.x, qy - robot.y) + 1.5 * d;
      if (cost >= best - 1e-9 || !valid(qx, qy, 0)) continue;
      best = cost; x = qx; y = qy;
    }
  }
  return { x, y };
}
