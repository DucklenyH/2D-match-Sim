//! Red geometry in metres from kickoff/field-cad.md. Blue is a half turn.
use sim_core::*;
use std::sync::OnceLock;
pub const SIZE: V = v(16.4592, 8.2296);
pub const R: f64 = 0.5;
pub const TANK: V = v(3.05, 6.71);
pub const BONUS: V = v(8.2296, 4.1148);
pub const TANK_R: f64 = 0.6096;
pub const BATTER: [V; 5] = [v(16.46, 5.84), v(16.46, 6.55), v(13.53, 8.23), v(13.12, 7.53), v(16.06, 5.84)];
pub const DIVIDER: [V; 3] = [v(13.54, 8.23), v(12.52, 8.23), v(12.52, 6.49)];
pub const DUNK_ZONE: [V; 5] = [v(16.46, 4.25), v(16.46, 5.61), v(13.12, 7.53), v(12.87, 7.09), v(12.55, 6.49)];
pub const TANK_ZONE: [V; 7] = [
    v(0., 5.82), v(3.05, 5.82), v(3.48, 5.95), v(3.8, 6.26), v(3.92, 6.7), v(3.92, 8.23), v(0., 8.23),
];
pub const LOAD_ZONE: [V; 4] = [v(3.94, 0.), v(6.95, 0.), v(6.95, 0.8), v(3.94, 0.8)];
/// Robot places for the low, middle and high hoop. Low and middle use 0.12 m of the rim's spare width.
pub const DOCK: [V; 3] = [v(15.25, 5.70), v(13.43, 6.74), v(14.34, 6.22)];
pub const STATION: [V; 2] = [v(4.52, 0.56), v(5.56, 0.56)];
pub const BOX: V = v(4.65, 0.);
pub const DRAIN: V = v(1.5, 7.1);
pub const FRONT: V = v(13.2, 4.7);
pub const WAITS: [V; 4] = [v(14.6, 4.9), v(1.9, 5.4), v(6.4, 1.4), v(8.2, 5.9)];

pub fn w(side: usize, p: V) -> V {
    if side == 0 { p } else { SIZE - p }
}
/// A polygon's edges: start, whole edge, direction and squared length.
type Edges = Vec<(V, V, V, f64)>;
/// Edges of the polygons above, prepared once.
fn edges(q: &[V]) -> &'static Edges {
    static M: OnceLock<[Edges; 5]> = OnceLock::new();
    let all = M.get_or_init(|| {
        [&BATTER[..], &DIVIDER, &DUNK_ZONE, &TANK_ZONE, &LOAD_ZONE].map(|q| {
            (0..q.len())
                .map(|i| {
                    let (a, b) = (q[i], q[(i + 1) % q.len()]);
                    let e = b - a;
                    (a, e, e.unit(), e.sq())
                })
                .collect()
        })
    });
    // Four of the five differ in length; the second point tells the other two apart.
    let k = match q.len() {
        3 => 1,
        7 => 3,
        4 => 4,
        _ => (q[1].y != BATTER[1].y) as usize * 2,
    };
    debug_assert!(q.iter().zip(&all[k]).all(|(p, e)| *p == e.0));
    &all[k]
}
/// Signed distance to one of the convex anticlockwise polygons above. Negative inside.
pub fn poly(p: V, q: &[V]) -> f64 {
    let (mut inside, mut out) = (f64::NEG_INFINITY, f64::INFINITY);
    for &(a, e, unit, sq) in edges(q) {
        let d = p - a;
        inside = inside.max(-unit.cross(d));
        let u = (d.dot(e) / sq).clamp(0., 1.);
        out = out.min((p - (a + e * u)).sq());
    }
    if inside <= 0. { inside } else { out.sqrt() }
}
/// `poly(p, q) < r` for a positive r is false for most robots without looking at every edge.
fn beyond(p: V, q: &[V], r: f64) -> bool {
    edges(q).iter().any(|&(a, _, unit, _)| -unit.cross(p - a) > r + 1e-9)
}
fn push(p: V, r: f64, q: &[V]) -> Option<V> {
    let (mut near, mut best) = (f64::INFINITY, V::ZERO);
    if beyond(p, q, r) {
        return None;
    }
    let d = poly(p, q);
    if d >= r {
        return None;
    }
    for i in 0..q.len() {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        let e = b - a;
        let c = a + e * ((p - a).dot(e) / e.sq()).clamp(0., 1.);
        if p.dist(c) < near {
            near = p.dist(c);
            best = c
        }
    }
    Some(if d > 1e-9 { best + (p - best).unit() * r } else { best + (best - p).unit() * r })
}
pub fn tanks() -> &'static Field {
    static F: OnceLock<Field> = OnceLock::new();
    F.get_or_init(|| Field {
        size: SIZE,
        // The small circles close the 0.92 m gaps behind the tanks, too narrow for a robot.
        solids: [(w(0, TANK), TANK_R), (w(1, TANK), TANK_R), (BONUS, TANK_R), (w(0, v(3.05, 7.75)), 0.35), (w(1, v(3.05, 7.75)), 0.35)]
            .map(|(p, r)| Circle { p, r })
            .to_vec(),
    })
}
fn corner(p: V) -> bool {
    p.x > 11.8 && p.y > 5.1
}
pub fn clear(p: V, r: f64) -> bool {
    tanks().clear(p, r)
        && [p, SIZE - p]
            .iter()
            .all(|&q| {
                let free = |shape: &[V]| beyond(q, shape, r) || poly(q, shape) >= r - 1e-6;
                !corner(q) || free(&BATTER) && free(&DIVIDER)
            })
}
pub fn contain(b: &mut Body) {
    tanks().contain(b);
    for s in 0..2 {
        let q = w(s, b.p);
        if corner(q) {
            for shape in [&BATTER[..], &DIVIDER[..]] {
                if let Some(c) = push(w(s, b.p), b.r, shape) {
                    let c = w(s, c);
                    let n = (c - b.p).unit();
                    b.p = c;
                    b.vel = b.vel - n * b.vel.dot(n).min(0.);
                }
            }
        }
    }
    b.p = tanks().clamp(b.p, b.r)
}
pub fn graph() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        let mut solids = tanks().solids.clone();
        for s in 0..2 {
            for (x, y, r) in [(12.6, 6.64, 0.08), (12.67, 7.0, 0.15), (12.8, 7.5, 0.28), (12.95, 7.9, 0.33)] {
                solids.push(Circle { p: w(s, v(x, y)), r })
            }
        }
        Graph::new(&Field { size: SIZE, solids }, R + 0.02)
    })
}
/// Is a robot protected here by G14?
pub fn safe(side: usize, p: V) -> bool {
    let q = w(side, p);
    // Boxes around the zones, the first two grown by a robot. Most robots are outside all of them.
    const M: f64 = R + 1e-6;
    let boxed = |lo: V, hi: V, m: f64| q.x > lo.x - m && q.x < hi.x + m && q.y > lo.y - m && q.y < hi.y + m;
    (boxed(v(12.55, 4.25), v(16.46, 7.53), M) || boxed(v(3.94, 0.), v(6.95, 0.8), M) || boxed(v(0., 5.82), v(3.92, 8.23), 0.))
        && safe_near(q)
}
fn safe_near(q: V) -> bool {
    poly(q, &DUNK_ZONE) < R || poly(q, &LOAD_ZONE) < R || poly(q, &TANK_ZONE) <= -R + 1e-6
}
/// Loose electrolytes are counted on half metre cells.
pub const NX: usize = 33;
pub const NY: usize = 18;
pub const CELL: f64 = 0.5;
pub fn cell_at(c: usize) -> V {
    static M: OnceLock<[V; NX * NY]> = OnceLock::new();
    M.get_or_init(|| {
        std::array::from_fn(|c| {
            v(
                ((c % NX) as f64 + 0.5) * SIZE.x / NX as f64,
                ((c / NX) as f64 + 0.5) * SIZE.y / NY as f64,
            )
        })
    })[c]
}
/// Directions of the twelve places around the bonus tank and the three beside a tank.
pub fn ring() -> &'static ([V; 12], [V; 3]) {
    static M: OnceLock<([V; 12], [V; 3])> = OnceLock::new();
    M.get_or_init(|| {
        let at = |a: f64| {
            let (s, c) = a.sin_cos();
            v(c, s)
        };
        (
            std::array::from_fn(|k| at(k as f64 * std::f64::consts::PI / 6.)),
            [330f64, 274., 386.].map(|a| at(a.to_radians())),
        )
    })
}
#[test]
fn prepared_edges_change_nothing() {
    let original = |p: V, q: &[V]| {
        let (mut inside, mut out) = (f64::NEG_INFINITY, f64::INFINITY);
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            let e = b - a;
            inside = inside.max(-e.unit().cross(p - a));
            let u = ((p - a).dot(e) / e.sq()).clamp(0., 1.);
            out = out.min(p.dist(a + e * u));
        }
        if inside <= 0. { inside } else { out }
    };
    let mut r = Random(4);
    for _ in 0..400_000 {
        let p = v(17. * r.draw() - 0.2, 8.6 * r.draw() - 0.2);
        for q in [&BATTER[..], &DIVIDER, &DUNK_ZONE, &TANK_ZONE, &LOAD_ZONE] {
            let d = original(p, q);
            assert_eq!(poly(p, q).to_bits(), d.to_bits(), "{p:?} {q:?}");
            for r in [0.06, 0.12, 0.5, 0.51] {
                assert!(!beyond(p, q, r) || d >= r);
            }
        }
    }
}
#[test]
fn safe_boxes_change_nothing() {
    let mut inside = 0;
    for a in 0..1690 {
        for b in 0..860 {
            let p = v(a as f64 * 0.01 - 0.2, b as f64 * 0.01 - 0.2);
            for side in 0..2 {
                assert_eq!(safe(side, p), safe_near(w(side, p)), "{side} {p:?}");
                inside += safe(side, p) as u32;
            }
        }
    }
    assert!(inside > 1000);
}
/// Where a ball landing in each cell comes to rest, moved to the nearest place an intake can reach.
pub fn cell_of(p: V) -> usize {
    static M: OnceLock<Vec<usize>> = OnceLock::new();
    let m = M.get_or_init(|| {
        let ok: Vec<bool> = (0..NX * NY)
            .map(|c| {
                let p = cell_at(c);
                clear(p, 0.06)
                    && (0..NX * 2 * NY * 2).any(|k| {
                        let q = v((k % (NX * 2)) as f64 * 0.25, (k / (NX * 2)) as f64 * 0.25);
                        q.dist(p) < 0.68 && clear(q, R)
                    })
            })
            .collect();
        (0..NX * NY)
            .map(|c| {
                (0..NX * NY)
                    .filter(|&k| ok[k])
                    .min_by(|&a, &b| cell_at(a).dist(cell_at(c)).total_cmp(&cell_at(b).dist(cell_at(c))))
                    .unwrap()
            })
            .collect()
    });
    let x = ((p.x / SIZE.x * NX as f64) as isize).clamp(0, NX as isize - 1) as usize;
    let y = ((p.y / SIZE.y * NY as f64) as isize).clamp(0, NY as isize - 1) as usize;
    m[y * NX + x]
}
/// Collection areas are blocks of 3 by 3 cells.
pub const BLOCKS: usize = 11 * 6;
pub fn block(c: usize) -> usize {
    c / NX / 3 * 11 + c % NX / 3
}
