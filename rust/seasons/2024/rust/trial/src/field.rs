//! Geometry read from manual figures 5-4, 5-9 and 6-2. Points are written in the
//! blue frame ("own frame"); `own` mirrors them for red (side 1).
use sim_core::*;
use std::sync::OnceLock;

pub const L: f64 = 16.54;
pub const W: f64 = 8.21;
pub const R: f64 = 0.45;
pub const WING: f64 = 5.87;
pub const START_X: f64 = 1.93;
pub const SPEAKER: V = v(0., 5.555);
pub const LEGS: [V; 3] = [v(3.27, 4.105), v(5.64, 5.40), v(5.64, 2.81)];
pub const CORE: V = v(4.88, 4.105);
pub const ZONE: [V; 3] = [v(3.07, 4.105), v(5.87, 5.72), v(5.87, 2.49)];
pub const AMP: V = v(1.84, W - R - 0.03);
pub const NEAR: [V; 3] = [v(1.45, 5.555), v(0.97, 6.60), v(0.97, 4.51)];
pub const FAR: [V; 5] = [
    v(2.62, 4.105), // touching the podium
    v(3.0, 5.555),
    v(2.7, 6.75),
    v(4.2, 6.45),
    v(5.9, 6.7),
];
pub const STARTS: [V; 4] = [v(1.46, 5.555), v(1.38, 6.95), v(1.38, 4.1), v(1.38, 2.5)];
pub const LANDINGS: [V; 5] = [v(2.7, 6.3), v(2.6, 3.2), v(7.0, 1.3), v(9.6, 1.5), v(7.2, 6.4)];
/// For reports. The first two lie in the own wing, the fourth beyond the centre line.
pub const LANDING_NAMES: [&str; 5] = ["wing, amp side", "wing, source side", "midfield, source side, near half", "midfield, source side, far half", "midfield, amp side, near half"];
pub const BLOCKS: [V; 3] = [v(2.8, 1.9), v(8.27, 2.2), v(L - 3.4, 6.3)];
pub const WAITS: [V; 2] = [v(3.6, 6.9), v(7.2, 1.9)];
const SRC_A: V = v(14.70, 0.);
const SRC_N: V = v(-0.4957, 0.8685);

pub fn own(side: usize, p: V) -> V {
    if side == 0 { p } else { v(L - p.x, p.y) }
}
pub fn source_lane(k: usize) -> V {
    let along = v(0.8685, 0.4957);
    v(15.62, 0.525) + along * (if k == 0 { -0.45 } else { 0.45 }) + SRC_N * (R + 0.05)
}
/// Chain 0 faces the amp, 1 faces the centre line, 2 faces the source side.
pub fn climb_place(chain: usize, lane: usize) -> V {
    let (a, b) = [(0, 1), (1, 2), (2, 0)][chain];
    let along = (LEGS[b] - LEGS[a]).unit();
    let mid = (LEGS[a] + LEGS[b]) * 0.5;
    let n = along.perp();
    CORE + n * (0.80 + R + 0.06) + along * ((mid - CORE).dot(along) + [-0.47, 0.47][lane])
}
// All tests below take own-frame positions of a robot centre.
pub fn in_source(p: V) -> bool {
    p.x > 14.0 && (p - SRC_A).dot(SRC_N) < 0.48 + R
}
pub fn in_amp(p: V) -> bool {
    p.x - R < 3.30 && p.y + R > W - 0.45
}
pub fn on_podium(p: V) -> bool {
    p.x < 3.27 && p.dist(v(3.17, 4.105)) < R + 0.17
}
fn segment(p: V, a: V, b: V) -> f64 {
    let d = b - a;
    p.dist(a + d * ((p - a).dot(d) / d.sq()).clamp(0., 1.))
}
pub fn on_stage_zone(p: V) -> bool {
    let z = ZONE;
    let c = [0, 1, 2].map(|i| (z[(i + 1) % 3] - z[i]).cross(p - z[i]));
    c.iter().all(|&k| k >= 0.) || c.iter().all(|&k| k <= 0.)
        || (0..3).any(|i| segment(p, z[i], z[(i + 1) % 3]) < R)
}
pub fn line_hits(a: V, b: V, p: V, r: f64) -> bool {
    segment(p, a, b) < r
}
pub struct Map {
    pub field: Field,
    pub graph: Graph,
}
/// Index 0: robots that fit under the stage. Index 1: tall robots.
pub fn maps() -> &'static [Map; 2] {
    static M: OnceLock<[Map; 2]> = OnceLock::new();
    M.get_or_init(|| {
        [false, true].map(|tall| {
            let mut solids = vec![];
            for s in 0..2 {
                let mut add = |p: V, r: f64| solids.push(Circle { p: own(s, p), r });
                add(v(0.1, 5.555), 0.82);
                add(v(15.62, 0.525) - SRC_N * 3., 3.);
                for l in LEGS {
                    add(l, 0.2)
                }
                if tall {
                    add(CORE, 0.80)
                }
            }
            let field = Field { size: v(L, W), solids };
            let graph = Graph::new(&field, R);
            Map { field, graph }
        })
    })
}
/// Nearest place where a robot fits.
pub fn fit(f: &Field, mut p: V) -> V {
    for _ in 0..3 {
        for o in &f.solids {
            let d = p - o.p;
            let m = o.r + R + 0.02;
            if d.sq() < m * m {
                p = o.p + if d.sq() > 1e-9 { d.unit() } else { v(1., 0.) } * m
            }
        }
        p = f.clamp(p, R + 0.01);
    }
    p
}
