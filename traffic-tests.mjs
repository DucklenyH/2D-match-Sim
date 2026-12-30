// Tests for traffic.js: node --test traffic-tests.mjs
// A small world with round bodies, the real acceleration limit and two motion
// models drives robots through typical meetings. Contact is measured along the
// whole of each step, not only at its end.
import test from "node:test";
import assert from "node:assert/strict";
import { steer } from "./traffic.js";

function random(seed) {
  let s = seed >>> 0;
  return () => { s = s + 0x6D2B79F5 >>> 0; let t = s; t = Math.imul(t ^ t >>> 15, t | 1); t ^= t + Math.imul(t ^ t >>> 7, t | 61); return ((t ^ t >>> 14) >>> 0) / 4294967296; };
}
const W = 16.5, H = 8.2;
function robot(id, side, x, y, goal, more = {}) {
  return { id, side, x, y, vx: 0, vy: 0, r: 0.45, speed: 4.5, acceleration: 5.5, goal, ...more };
}
// walls: [x0,y0,x1,y1]; solids: {x,y,r}
function world(more = {}) {
  const w = { width: W, height: H, walls: [], solids: [], dt: 0.05, engine: "accelerate", ...more };
  w.clear = (x, y, r) => {
    if (x < r || y < r || x > w.width - r || y > w.height - r) return false;
    for (const [a, b, c, d] of w.walls) { const dx = x - Math.max(a, Math.min(c, x)), dy = y - Math.max(b, Math.min(d, y)); if (dx * dx + dy * dy < r * r) return false; }
    for (const s of w.solids) if ((x - s.x) ** 2 + (y - s.y) ** 2 < (r + s.r) ** 2) return false;
    return true;
  };
  return w;
}
function route(b, dt, solids = []) {
  if (b.fixed || !b.goal) return { vx: 0, vy: 0 };
  while (b.path && b.path.length && Math.hypot(b.path[0].x - b.x, b.path[0].y - b.y) < 0.6) b.path.shift();
  const t = b.path && b.path.length ? b.path[0] : b.goal;
  const dx = t.x - b.x, dy = t.y - b.y, d = Math.hypot(dx, dy);
  if (d < 1e-6) return { vx: 0, vy: 0 };
  const s = b.path && b.path.length ? b.speed : Math.min(b.speed, Math.sqrt(1.5 * b.acceleration * d), d / dt);
  // Drive along the tangent of the first round solid in the way.
  let ux = dx / d, uy = dy / d, first = d;
  for (const o of solids) {
    const ox = o.x - b.x, oy = o.y - b.y, far = Math.hypot(ox, oy), keep = o.r + b.r + 0.08;
    const along = (ox * dx + oy * dy) / d, across = (dx * oy - dy * ox) / d;
    if (along <= 0 || along >= first || Math.abs(across) >= keep) continue;
    first = along;
    const turn = far > keep ? Math.asin(keep / far) : Math.PI / 2 + 0.1, side = across > 0 ? -1 : 1;
    const c = Math.cos(turn), q = Math.sin(turn) * side;
    ux = (ox * c - oy * q) / far; uy = (oy * c + ox * q) / far;
  }
  return { vx: ux * s, vy: uy * s };
}
function move(b, out, w) {
  if (b.fixed) { b.vx = b.vy = 0; return; }
  const most = b.acceleration * w.dt;
  if (w.engine === "heading") {
    const s = Math.hypot(out.vx, out.vy), now = Math.hypot(b.vx, b.vy);
    const next = Math.min(b.speed, s > now ? Math.min(s, now + most) : Math.max(s, now - most));
    if (s > 1e-6) { b.hx = out.vx / s; b.hy = out.vy / s; }
    b.vx = (b.hx || 0) * next; b.vy = (b.hy || 0) * next;
  } else {
    let dx = out.vx - b.vx, dy = out.vy - b.vy; const c = Math.hypot(dx, dy);
    if (c > most) { dx *= most / c; dy *= most / c; }
    b.vx += dx; b.vy += dy; const s = Math.hypot(b.vx, b.vy);
    if (s > b.speed) { b.vx *= b.speed / s; b.vy *= b.speed / s; }
  }
  b.x += b.vx * w.dt; b.y += b.vy * w.dt;
}
function collide(bots, w) {
  for (let i = 0; i < bots.length; i++) for (let j = i + 1; j < bots.length; j++) {
    const a = bots[i], b = bots[j]; if (a.gone || b.gone) continue;
    let dx = b.x - a.x, dy = b.y - a.y, d = Math.hypot(dx, dy); const over = a.r + b.r - d;
    if (over <= 0) continue;
    if (d < 1e-9) { dx = 1; dy = 0; d = 1; }
    dx /= d; dy /= d;
    const ma = a.fixed ? 0 : b.fixed ? 1 : 0.5, mb = b.fixed ? 0 : 1 - ma;
    a.x -= dx * over * ma; a.y -= dy * over * ma; b.x += dx * over * mb; b.y += dy * over * mb;
    const v = (b.vx - a.vx) * dx + (b.vy - a.vy) * dy;
    if (v < 0) { a.vx += dx * v * ma; a.vy += dy * v * ma; b.vx -= dx * v * mb; b.vy -= dy * v * mb; }
  }
  for (const b of bots) {
    if (b.gone) continue;
    if (b.x < b.r) { b.x = b.r; b.vx = Math.max(0, b.vx); } if (b.x > w.width - b.r) { b.x = w.width - b.r; b.vx = Math.min(0, b.vx); }
    if (b.y < b.r) { b.y = b.r; b.vy = Math.max(0, b.vy); } if (b.y > w.height - b.r) { b.y = w.height - b.r; b.vy = Math.min(0, b.vy); }
    const push = (cx, cy, r) => { const dx = b.x - cx, dy = b.y - cy, d = Math.hypot(dx, dy); if (d >= r || d < 1e-9) return; const nx = dx / d, ny = dy / d; b.x = cx + nx * r; b.y = cy + ny * r; const v = b.vx * nx + b.vy * ny; if (v < 0) { b.vx -= nx * v; b.vy -= ny * v; } };
    for (const [x0, y0, x1, y1] of w.walls) push(Math.max(x0, Math.min(x1, b.x)), Math.max(y0, Math.min(y1, b.y)), b.r);
    for (const s of w.solids) push(s.x, s.y, b.r + s.r);
  }
}
// closest approach during a tick, less the radii
function gapDuring(a, b, a0, b0) {
  const x = b0.x - a0.x, y = b0.y - a0.y, ex = b.x - a.x - x, ey = b.y - a.y - y, ee = ex * ex + ey * ey;
  const s = ee > 1e-15 ? Math.max(0, Math.min(1, -(x * ex + y * ey) / ee)) : 0;
  return Math.hypot(x + ex * s, y + ey * s) - a.r - b.r;
}

const TOLERANCE = -1e-3; // a millimetre of overlap counts as contact

// Drives all robots until they arrive. A robot with then: {x, y} works for work
// seconds at its goal and leaves for then. ignores: id lets it touch that robot.
function run(start, w, { max = 20, mode = "steer", options = {}, work = 0, share = false, record } = {}) {
  const bots = start.map(b => ({ ...b, goal: b.goal && { ...b.goal }, path: b.path && b.path.map(p => ({ ...p })) }));
  let contact = 0, gap = Infinity, ticks = 0;
  const time = {}, track = [];
  for (; ticks * w.dt < max; ticks++) {
    const wants = bots.map(b => route(b, w.dt, w.solids));
    if (share) bots.forEach((b, i) => { b.want = wants[i]; });
    const outs = bots.map((b, i) => b.fixed || mode === "straight" ? wants[i]
      : steer(b, wants[i], bots.map(o => o.id === b.ignores ? { ...o, ignore: true } : o), { dt: w.dt, clear: w.clear, ...options }));
    const old = bots.map(b => ({ x: b.x, y: b.y }));
    bots.forEach((b, i) => move(b, outs[i], w));
    const hit = new Set();
    for (let i = 0; i < bots.length; i++) for (let j = i + 1; j < bots.length; j++) {
      const g = gapDuring(bots[i], bots[j], old[i], old[j]);
      gap = Math.min(gap, g);
      if (g < TOLERANCE) hit.add(i).add(j);
    }
    contact += hit.size;
    collide(bots, w);
    if (record) track.push(bots.map(b => [b.x, b.y]));
    for (const b of bots) {
      if (b.parked) continue;
      if (b.fixed) { if ((b.left -= w.dt) <= 0) { b.fixed = false; b.goal = b.then; b.then = undefined; } continue; }
      if (time[b.id] === undefined && Math.hypot(b.x - b.goal.x, b.y - b.goal.y) < 0.1 && Math.hypot(b.vx, b.vy) < 0.8) {
        time[b.id] = (ticks + 1) * w.dt;
        if (b.then) { b.fixed = true; b.left = work; b.vx = b.vy = 0; }
      }
    }
    if (bots.every(b => b.parked || time[b.id] !== undefined && !b.then && !b.fixed)) break;
  }
  return { contact, gap, time, track, ticks, bots };
}

const ENGINES = [["accelerate", 0.05], ["heading", 0.1]];

// Every robot arrives without contact, at most factor times as late as alone.
function check(name, build, factor, { slack = 0, ...options } = {}) {
  for (const [engine, dt] of ENGINES) test(`${name} (${engine})`, t => {
    const [bots, more] = build();
    const w = world({ engine, dt, ...more });
    const result = run(bots, w, options);
    const ratios = bots.filter(b => !b.parked).map(b => {
      assert.ok(result.time[b.id] !== undefined, `robot ${b.id} arrives`);
      return result.time[b.id] / run([b], w, { ...options, mode: "straight" }).time[b.id];
    });
    t.diagnostic(`smallest gap ${result.gap.toFixed(3)} m, time against driving alone ${ratios.map(r => r.toFixed(2)).join(" ")}`);
    assert.ok(result.gap >= TOLERANCE - slack, `no contact, smallest gap ${result.gap}`);
    assert.ok(Math.max(...ratios) <= factor, `at most ${factor} times as long: ${ratios}`);
  });
}

const NARROW = { walls: [[7.7, 0, 8.3, 3.35], [7.7, 4.65, 8.3, 8.2]] };       // 1.3 m wide
const parked = (id, x, y, more) => robot(id, 0, x, y, { x, y }, { fixed: true, parked: true, ...more });

check("head-on in the open", () => [[robot(0, 0, 2, 4, { x: 14, y: 4 }), robot(1, 1, 14, 4, { x: 2, y: 4 })]], 1.15);
check("head-on in a gap wide enough for one", () => [[robot(0, 0, 3, 4, { x: 13, y: 4 }), robot(1, 1, 12, 4, { x: 4, y: 4 })], NARROW], 2.3);
check("three robots sent to one spot", () => [[
  robot(0, 0, 4, 4, { x: 1, y: 4 }, { then: { x: 8, y: 1.5 } }),
  robot(1, 0, 5, 6, { x: 1, y: 4 }, { then: { x: 8, y: 7 } }),
  robot(2, 0, 6, 3, { x: 1, y: 4 }, { then: { x: 8, y: 4 } })]], 4, { work: 0.6 });
check("a parked robot on the path", () => [[robot(0, 0, 3, 4, { x: 13, y: 4 }), parked(1, 8, 4)]], 1.15);
test("ignore: true allows contact, and only then", () => {
  for (const [engine, dt] of ENGINES) {
    const w = world({ engine, dt });
    const push = more => run([robot(0, 0, 4, 4, { x: 8, y: 4 }, more), parked(1, 8, 4)], w, { max: 6 });
    assert.ok(push({ ignores: 1 }).contact > 0, "contact with a parked robot when ignored");
    assert.equal(push({}).contact, 0, "it waits beside it otherwise");
    const meet = both => run([robot(0, 0, 4, 4, { x: 12, y: 4 }, both && { ignores: 1 }), robot(1, 1, 12, 4, { x: 4, y: 4 }, both && { ignores: 0 })], w, { max: 6 });
    assert.ok(meet(true).contact > 0, "contact head-on when both ignore");
    assert.equal(meet(false).contact, 0, "none otherwise");
  }
});

// A random tight scene: six robots, one of them asked.
function scene(rnd) {
  const bots = [];
  while (bots.length < 6) {
    const i = bots.length, a = rnd() * 2 * Math.PI, s = rnd() * 4;
    bots.push(robot(i, i < 3 ? 0 : 1, 5.5 + rnd() * 5.5, 1.5 + rnd() * 5, { x: 1 + rnd() * 14, y: 1 + rnd() * 6 },
      { vx: Math.cos(a) * s, vy: Math.sin(a) * s, r: 0.35 + rnd() * 0.13, fixed: rnd() < 0.15 }));
    if (bots[i].fixed) bots[i].vx = bots[i].vy = 0;
  }
  const me = bots[rnd() * 6 | 0];
  me.fixed = false;
  return { me, want: route(me, 0.05), bots };
}

const WALLS = { walls: [[7, 0, 7.4, 2]], solids: [{ x: 10, y: 5, r: 0.5 }] };
const mirrorOf = o => ({ ...o, side: 1 - o.side, x: W - o.x, vx: -o.vx, goal: o.goal && { x: W - o.goal.x, y: o.goal.y } });
const turnOf = o => ({ ...o, side: 1 - o.side, x: W - o.x, y: H - o.y, vx: -o.vx, vy: -o.vy, goal: o.goal && { x: W - o.goal.x, y: H - o.goal.y } });
const mirrorWorld = { walls: [[W - 7.4, 0, W - 7, 2]], solids: [{ x: W - 10, y: 5, r: 0.5 }] };
const turnWorld = { walls: [[W - 7.4, H - 2, W - 7, H]], solids: [{ x: W - 10, y: H - 5, r: 0.5 }] };

test("mirroring or turning the field gives the mirrored or turned answer, in any order, with other ids", () => {
  const rnd = random(5), clear = world(WALLS).clear, mirrored = world(mirrorWorld).clear, turned = world(turnWorld).clear;
  const near = (a, b, text) => assert.ok(Math.hypot(a.vx - b.vx, a.vy - b.vy) < 1e-6, `${text}: ${JSON.stringify([a, b])}`);
  for (let k = 0; k < 1500; k++) {
    const { me, want, bots } = scene(rnd);
    const out = steer(me, want, bots, { clear });
    assert.deepEqual(steer(me, want, [...bots].reverse(), { clear }), out, "order");
    assert.deepEqual(steer(me, want, bots, { clear }), out, "repeat");
    const m = steer(mirrorOf(me), { vx: -want.vx, vy: want.vy }, bots.map(mirrorOf), { clear: mirrored });
    near({ vx: -m.vx, vy: m.vy }, out, "mirror");
    const t = steer(turnOf(me), { vx: -want.vx, vy: -want.vy }, bots.map(turnOf), { clear: turned });
    near({ vx: -t.vx, vy: -t.vy }, out, "turn");
    // The usual case: the ids stay with the colours, so they change robots.
    const swap = o => ({ ...mirrorOf(o), id: (o.id + 3) % 6 });
    const n = steer(swap(me), { vx: -want.vx, vy: want.vy }, bots.map(swap), { clear: mirrored });
    near({ vx: -n.vx, vy: n.vy }, out, "mirror with swapped ids");
  }
});

test("whole drives stay mirrored and turned, also in exact ties", () => {
  const starts = [];
  for (let k = 1; k <= 20; k++) starts.push(crossing(k));
  const tied = [robot(0, 0, 2, 3, { x: 14, y: 3 }), robot(3, 1, 14, 3, { x: 2, y: 3 }), robot(1, 0, 4, 6, { x: 12, y: 6 }), parked(4, 8, 6)];
  starts.push(tied);
  for (const [engine, dt] of ENGINES) for (const start of starts) {
    const w = world({ engine, dt });
    const go = (bots, symmetry) => run(bots, w, { record: true, options: { symmetry } }).track;
    const a = go(start, "mirror"), b = go(start.map(mirrorOf), "mirror"), c = go(start, "rotate"), d = go(start.map(turnOf), "rotate");
    assert.equal(a.length, b.length); assert.equal(c.length, d.length);
    a.forEach((row, t) => row.forEach(([x, y], i) => assert.ok(Math.hypot(W - x - b[t][i][0], y - b[t][i][1]) < 1e-6, `mirror, step ${t}`)));
    c.forEach((row, t) => row.forEach(([x, y], i) => assert.ok(Math.hypot(W - x - d[t][i][0], H - y - d[t][i][1]) < 1e-6, `turn, step ${t}`)));
  }
});

// Six robots with random sizes, starts and goals, every trip at least 5 m.
function crossing(seed) {
  const rnd = random(seed * 7919), bots = [];
  const place = (r, taken, from) => {
    for (;;) {
      const p = { x: 0.7 + rnd() * (W - 1.4), y: 0.7 + rnd() * (H - 1.4) };
      if (taken.every(q => Math.hypot(q.x - p.x, q.y - p.y) > r + q.r + 0.3) && (!from || Math.hypot(from.x - p.x, from.y - p.y) > 5)) return p;
    }
  };
  for (let i = 0; i < 6; i++) {
    const r = 0.35 + rnd() * 0.13, s = place(r, bots), g = place(r, bots.map(b => ({ ...b.goal, r: b.r })), s);
    bots.push(robot(i, i < 3 ? 0 : 1, s.x, s.y, g, { r, speed: 4 + rnd() * 1.5, acceleration: 4 + rnd() * 3 }));
  }
  return bots;
}

test("random crossings: contact, arrivals and delay against driving straight", t => {
  const N = 150;
  for (const [engine, dt] of ENGINES) {
    const w = world({ engine, dt }), row = {};
    for (const mode of ["straight", "steer", "share"]) {
      let contact = 0, ticks = 0, arrived = 0, delay = 0, worst = 0, touched = 0;
      const colour = [0, 0];
      for (let seed = 1; seed <= N; seed++) {
        const bots = crossing(seed), r = run(bots, w, { mode: mode === "share" ? "steer" : mode, share: mode === "share" });
        contact += r.contact; ticks += 6 * (r.ticks + 1); if (r.contact) touched++;
        for (const b of bots) {
          if (r.time[b.id] === undefined) continue;
          const late = r.time[b.id] - run([b], w, { mode: "straight" }).time[b.id];
          arrived++; delay += late; colour[b.side] += late; worst = Math.max(worst, late);
        }
      }
      row[mode] = { contact: contact / ticks, arrived: arrived / (6 * N), delay: delay / arrived, worst, touched: touched / N };
      const q = row[mode];
      t.diagnostic(`${engine} ${mode.padEnd(8)} contact ${(100 * q.contact).toFixed(3)}% of robot time, runs with contact ${(100 * q.touched).toFixed(1)}%, arrived ${(100 * q.arrived).toFixed(1)}%, mean delay ${q.delay.toFixed(2)} s (side 0 ${(2 * colour[0] / arrived).toFixed(2)}, side 1 ${(2 * colour[1] / arrived).toFixed(2)}), worst ${worst.toFixed(1)} s`);
    }
    for (const q of [row.steer, row.share]) {
      assert.equal(q.arrived, 1, "every robot arrives");
      assert.ok(q.contact < 0.002 && q.contact < row.straight.contact / 20, `contact ${q.contact}`);
      assert.ok(q.delay < 0.6, `mean delay ${q.delay}`);
    }
  }
});
