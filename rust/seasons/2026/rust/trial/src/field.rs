//! Field geometry, routes and the hub clock. Metres and seconds, red wall at x = 0.
use sim_core::{V, v};

pub const W: f64 = 16.54;
pub const H: f64 = 8.07;
pub const DT: f64 = 0.1;
pub const R: f64 = 0.46;
pub const BALL: f64 = 0.075;
pub const LINE: f64 = 4.03;
pub const BACK: f64 = 5.22;
pub const HUB: V = v(4.625, 4.035);
pub const TOWER_Y: f64 = 3.8;
pub const TOWER_X: f64 = 1.15;
pub const COLS: usize = 12;
pub const ROWS: usize = 6;
pub const CELLS: usize = COLS * ROWS;

// Clock: AUTO 0-20, robots off 20-23, transition 23-33, shifts to 133, endgame to 163, assessment to 166.
pub const AUTO_END: f64 = 20.;
pub const TELEOP: f64 = 23.;
pub const SHIFTS: f64 = 33.;
pub const ENDGAME: f64 = 133.;
pub const END: f64 = 163.;
pub const FINAL: f64 = 166.;
pub const GRACE: f64 = 3.;

/// Turns a world position into the view of a side, and back. Blue is red rotated by 180 degrees.
pub fn rel(side: usize, p: V) -> V {
    if side == 0 { p } else { v(W - p.x, H - p.y) }
}
pub fn rel_dir(side: usize, d: V) -> V {
    if side == 0 { d } else { d * -1. }
}
pub fn cell(p: V) -> usize {
    let c = ((p.x / W * COLS as f64) as usize).min(COLS - 1);
    let r = ((p.y / H * ROWS as f64) as usize).min(ROWS - 1);
    c * ROWS + r
}
pub fn cell_center(k: usize) -> V {
    v(
        ((k / ROWS) as f64 + 0.5) * W / COLS as f64,
        ((k % ROWS) as f64 + 0.5) * H / ROWS as f64,
    )
}
/// The opponent's cell with the same place in its own view.
pub fn flip_cell(k: usize) -> usize {
    CELLS - 1 - k
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub a: V,
    pub b: V,
}
const fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> Rect {
    Rect {
        a: v(x0, y0),
        b: v(x1, y1),
    }
}
impl Rect {
    pub fn turn(self) -> Self {
        Rect {
            a: v(W - self.b.x, H - self.b.y),
            b: v(W - self.a.x, H - self.a.y),
        }
    }
    pub fn has(&self, p: V) -> bool {
        p.x > self.a.x && p.x < self.b.x && p.y > self.a.y && p.y < self.b.y
    }
    pub fn near(&self, p: V) -> V {
        v(p.x.clamp(self.a.x, self.b.x), p.y.clamp(self.a.y, self.b.y))
    }
}
pub const TRENCH: f64 = 1.279;
const HUB_BOX: Rect = rect(LINE, BACK, 3.44, 4.63);
const PILLAR_LOW: Rect = rect(LINE, BACK, TRENCH, 1.585);
const PILLAR_HIGH: Rect = rect(LINE, BACK, H - 1.585, H - TRENCH);
const TRENCH_LOW: Rect = rect(LINE, BACK, 0., TRENCH);
const TRENCH_HIGH: Rect = rect(LINE, BACK, H - TRENCH, H);
pub const TOWER: Rect = rect(0., TOWER_X, TOWER_Y - 0.5, TOWER_Y + 0.5);
/// Solid for every robot, then the trenches, which are solid only for a tall one.
pub fn solids(tall: bool) -> impl Iterator<Item = Rect> {
    let base = [HUB_BOX, PILLAR_LOW, PILLAR_HIGH, TOWER, TRENCH_LOW, TRENCH_HIGH];
    base.into_iter()
        .take(if tall { 6 } else { 4 })
        .flat_map(|r| [r, r.turn()])
}
pub fn clear(p: V, r: f64, tall: bool) -> bool {
    p.x >= r
        && p.y >= r
        && p.x <= W - r
        && p.y <= H - r
        && solids(tall).all(|s| (p - s.near(p)).sq() >= r * r - 1e-9)
}
pub fn contain(p: &mut V, vel: &mut V, r: f64, tall: bool) {
    for s in solids(tall) {
        let q = s.near(*p);
        let d = *p - q;
        if d.sq() >= r * r {
            continue;
        }
        let n = if d.sq() > 1e-12 {
            d.unit()
        } else if p.x < (s.a.x + s.b.x) / 2. {
            v(-1., 0.)
        } else {
            v(1., 0.)
        };
        let edge = if d.sq() > 1e-12 {
            q
        } else {
            v(if n.x < 0. { s.a.x } else { s.b.x }, p.y)
        };
        *p = edge + n * r;
        *vel = *vel - n * vel.dot(n).min(0.);
    }
    *p = v(p.x.clamp(r, W - r), p.y.clamp(r, H - r));
}
/// Bumps, hub and pillars stop a rolling ball. Trenches let it through.
pub fn ball_wall(p: V) -> bool {
    let inside = |x: f64| x > LINE && x < BACK;
    (inside(p.x) || inside(W - p.x)) && p.y > TRENCH && p.y < H - TRENCH
}
pub fn in_trench(p: V) -> bool {
    let inside = |x: f64| x > LINE && x < BACK;
    (inside(p.x) || inside(W - p.x)) && !(TRENCH..=H - TRENCH).contains(&p.y)
}
pub fn on_bump(p: V) -> bool {
    let m = 0.2;
    let inside = |x: f64| x > LINE - m && x < BACK + m;
    (inside(p.x) || inside(W - p.x)) && p.y > 1.5 && p.y < H - 1.5
}

/// Middle of each passage in y and how far a robot may be from it.
pub const LANES: [(f64, f64); 4] = [
    (TRENCH / 2., 0.17),
    (2.51, 0.44),
    (H - 2.51, 0.44),
    (H - TRENCH / 2., 0.17),
];
pub const BUMP_SPEED: f64 = 2.0;
const NEAR: f64 = LINE - 0.55;
const FAR: f64 = BACK + 0.55;

/// Time and next waypoint from `p` to `goal`. `busy` adds seconds to a passage (barrier, lane).
pub fn route(p: V, goal: V, speed: f64, tall: bool, busy: &[[f64; 4]; 2]) -> (f64, V) {
    route_in(p, goal, speed, tall, busy, 0.)
}
/// `slack` widens the band in which a robot counts as lined up with a passage. Without it a robot that touches the
/// side of a trench backs out and starts again. It changes the waypoint, never the time.
pub fn route_in(p: V, goal: V, speed: f64, tall: bool, busy: &[[f64; 4]; 2], slack: f64) -> (f64, V) {
    let gates = [(NEAR, FAR), (W - FAR, W - NEAR)];
    let right = goal.x >= p.x;
    // Barriers to cross, in order of travel. Being inside one counts as crossing it.
    let mut order = [0usize; 2];
    let mut n = 0;
    for k in if right { [0, 1] } else { [1, 0] } {
        let (a, b) = gates[k];
        let cross = if right { p.x < b - 0.05 && goal.x > a + 0.05 } else { p.x > a + 0.05 && goal.x < b - 0.05 };
        if cross {
            order[n] = k;
            n += 1;
        }
    }
    if n == 0 {
        return around_tower(p, goal, speed);
    }
    let slow = 1.6 / BUMP_SPEED - 1.6 / speed + 0.15;
    let pass = |k: usize, l: usize, from: V| -> Option<(V, V, f64)> {
        if tall && (l == 0 || l == 3) {
            return None;
        }
        let (c, tol) = LANES[l];
        let y = from.y.clamp(c - tol * 0.7, c + tol * 0.7);
        let (a, b) = gates[k];
        let (i, o) = if right { (a, b) } else { (b, a) };
        let extra = busy[k][l] + if l == 1 || l == 2 { slow } else { 0.05 };
        let inside = if right { from.x > i } else { from.x < i };
        let enter = if inside { v(from.x, y) } else { v(i, y) };
        let leave = v(if right { goal.x.min(o) } else { goal.x.max(o) }, y);
        Some((enter, leave, extra))
    };
    let mut best = (f64::INFINITY, goal);
    for l in 0..4 {
        let Some((e, o, x)) = pass(order[0], l, p) else { continue };
        let head = p.dist(e) + e.dist(o);
        let tail = if n == 1 {
            // A goal inside the passage needs its own lane.
            o.dist(goal) + if ball_wall(v((o.x + goal.x) / 2., goal.y)) && (o.y - goal.y).abs() > 0.5 { 3. } else { 0. }
        } else {
            let mut t = f64::INFINITY;
            for m in 0..4 {
                if let Some((e2, o2, x2)) = pass(order[1], m, o) {
                    t = t.min(o.dist(e2) + e2.dist(o2) + o2.dist(goal) + x2 * speed);
                }
            }
            t
        };
        let time = (head + tail) / speed + x;
        if time < best.0 {
            let tol = LANES[l].1 + slack;
            let aligned = (p.y - LANES[l].0).abs() < tol;
            let started = if right { p.x > e.x - 0.25 } else { p.x < e.x + 0.25 };
            let to = if aligned && started {
                o
            } else if !aligned && (p.x > LINE - 0.4 && p.x < BACK + 0.4 || W - p.x > LINE - 0.4 && W - p.x < BACK + 0.4) {
                // Wedged beside a passage: back out first.
                v(if right { gates[order[0]].0 } else { gates[order[0]].1 }, e.y)
            } else {
                e
            };
            best = (time, to);
        }
    }
    (best.0 + 0.35, best.1)
}
fn around_tower(p: V, goal: V, speed: f64) -> (f64, V) {
    for side in 0..2 {
        let (a, b) = (rel(side, p), rel(side, goal));
        let edge = TOWER_X + R + 0.05;
        if a.x.min(b.x) < edge && (a.y - TOWER_Y) * (b.y - TOWER_Y) < 0. {
            let u = (TOWER_Y - a.y) / (b.y - a.y);
            if a.x + (b.x - a.x) * u < edge {
                let s = (b.y - a.y).signum();
                let half = 0.5 + R + 0.05;
                let c1 = v(edge + 0.1, TOWER_Y - s * half);
                let c2 = v(edge + 0.1, TOWER_Y + s * half);
                let first = a.dist(c1) < 0.3 || (a.y - TOWER_Y) * -s < half - 0.05 && a.x > edge - 0.05;
                let d = a.dist(c1) + c1.dist(c2) + c2.dist(b);
                return (d / speed + 0.35, rel(side, if first { c2 } else { c1 }));
            }
        }
    }
    (p.dist(goal) / speed + 0.35, goal)
}

/// Is the hub of `side` lit? `winner` scored more in AUTO.
pub fn active(side: usize, winner: usize, t: f64) -> bool {
    if !(SHIFTS..ENDGAME).contains(&t) {
        return t < END;
    }
    let shift = [58., 83., 108.].iter().filter(|&&start| t >= start).count();
    (shift % 2 == 1) == (side == winner)
}
/// Does a ball that reaches the sensor now count? Up to 3 s after the light goes out it does.
pub fn counts(side: usize, winner: usize, t: f64) -> bool {
    t < FINAL && (active(side, winner, t) || active(side, winner, t - GRACE))
}
/// Seconds until the light of this hub changes.
pub fn until_change(side: usize, winner: usize, t: f64) -> f64 {
    if t < TELEOP {
        return SHIFTS - t;
    }
    if t >= ENDGAME {
        return END - t;
    }
    let now = active(side, winner, t);
    let mut s = if t < SHIFTS { SHIFTS } else { SHIFTS + ((t - SHIFTS) / 25.).floor() * 25. + 25. };
    while s < ENDGAME && active(side, winner, s) == now {
        s += 25.;
    }
    if s >= ENDGAME && now { END - t } else { s - t }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The comparison with each start gives the quotient, also one step beside a start.
    #[test]
    fn shifts_start_where_the_quotient_says() {
        for start in [SHIFTS, 58., 83., 108., ENDGAME] {
            for t in [f64::from_bits(start.to_bits() - 1), start, f64::from_bits(start.to_bits() + 1), start + 12.3] {
                for side in 0..2 {
                    let want = if (SHIFTS..ENDGAME).contains(&t) { (((t - SHIFTS) / 25.) as usize % 2 == 1) == (side == 0) } else { t < END };
                    assert_eq!(active(side, 0, t), want, "{t:?}")
                }
            }
        }
    }
}
