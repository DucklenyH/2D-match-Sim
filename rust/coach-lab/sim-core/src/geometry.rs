use serde::{Deserialize, Serialize};
#[derive(Copy, Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct V {
    pub x: f64,
    pub y: f64,
}
pub const fn v(x: f64, y: f64) -> V {
    V { x, y }
}
impl std::ops::Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        v(self.x + b.x, self.y + b.y)
    }
}
impl std::ops::Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        v(self.x - b.x, self.y - b.y)
    }
}
impl std::ops::Mul<f64> for V {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        v(self.x * k, self.y * k)
    }
}
impl V {
    pub const ZERO: Self = v(0., 0.);
    pub fn dot(self, b: V) -> f64 {
        self.x * b.x + self.y * b.y
    }
    pub fn cross(self, b: V) -> f64 {
        self.x * b.y - self.y * b.x
    }
    pub fn perp(self) -> Self {
        v(-self.y, self.x)
    }
    pub fn sq(self) -> f64 {
        self.dot(self)
    }
    pub fn len(self) -> f64 {
        self.sq().sqrt()
    }
    pub fn dist(self, b: Self) -> f64 {
        (self - b).len()
    }
    pub fn cap(self, m: f64) -> Self {
        if self.sq() > m * m {
            self * (m / self.len())
        } else {
            self
        }
    }
    pub fn unit(self) -> Self {
        let d = self.len();
        if d > 0. { self * (1. / d) } else { self }
    }
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Circle {
    pub p: V,
    pub r: f64,
}
#[derive(Debug)]
pub struct Field {
    pub size: V,
    pub solids: Vec<Circle>,
}
impl Field {
    pub fn clamp(&self, p: V, r: f64) -> V {
        v(p.x.clamp(r, self.size.x - r), p.y.clamp(r, self.size.y - r))
    }
    pub fn clear(&self, p: V, r: f64) -> bool {
        self.clamp(p, r) == p
            && self
                .solids
                .iter()
                .all(|o| (p - o.p).sq() >= (o.r + r).powi(2))
    }
    pub fn contain(&self, b: &mut Body) {
        if b.docked {
            return;
        }
        for o in &self.solids {
            let d = b.p - o.p;
            let m = o.r + b.r;
            if d.sq() < m * m {
                let n = d.unit();
                b.p = o.p + n * m;
                b.vel = b.vel - n * b.vel.dot(n).min(0.);
            }
        }
        b.p = self.clamp(b.p, b.r)
    }
    pub fn resolve(&self, a: &mut Body, b: &mut Body, grip: f64) -> Option<V> {
        let d = b.p - a.p;
        let m = a.r + b.r;
        if d.sq() >= m * m || a.docked && b.docked {
            return None;
        }
        let n = d.unit();
        let over = m - d.len();
        let partner = a.side == b.side;
        let share = if a.docked {
            0.
        } else if b.docked {
            1.
        } else if partner && a.staged != b.staged {
            b.staged as u8 as f64
        } else {
            0.5
        };
        a.p = a.p - n * (over * share);
        b.p = b.p + n * (over * (1. - share));
        let closing = (a.vel - b.vel).dot(n).max(0.);
        a.vel = a.vel - n * (closing * share);
        b.vel = b.vel + n * (closing * (1. - share));
        if !partner {
            let slide = (a.vel - b.vel).dot(n.perp()) * grip;
            a.vel = a.vel - n.perp() * (slide * share);
            b.vel = b.vel + n.perp() * (slide * (1. - share));
        }
        self.contain(a);
        self.contain(b);
        Some(n)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub p: V,
    pub vel: V,
    pub want: V,
    pub goal: Option<V>,
    pub r: f64,
    pub speed: f64,
    pub accel: f64,
    pub side: usize,
    pub docked: bool,
    pub staged: bool,
    pub driving: bool,
    pub pace: f64,
    pub angle: f64,
    pub face: Option<f64>,
}
impl Body {
    pub fn advance(&mut self, dt: f64, record_heading: bool) {
        self.vel = self.vel + (self.want - self.vel).cap(self.accel * dt);
        self.p = self.p + self.vel * dt;
        self.pace = self.vel.len();
        // Circular bodies only use heading for the replay.
        if !record_heading {
            return;
        }
        let face = self.face.unwrap_or_else(|| {
            if self.pace > 0.3 {
                self.vel.angle()
            } else {
                self.angle
            }
        });
        let delta = (face - self.angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        self.angle += delta.clamp(-7. * dt, 7. * dt);
    }
}
// Visibility graph for one clearance class. Compute shortest paths once.
pub struct Graph {
    solids: Vec<Circle>,
    nodes: Vec<V>,
    cost: Vec<f64>,
    next: Vec<usize>,
}
#[derive(Clone, Copy, Debug)]
pub struct Route {
    pub points: [V; 64],
    pub len: usize,
    pub step: usize,
}
impl Default for Route {
    fn default() -> Self {
        Self {
            points: [V::ZERO; 64],
            len: 0,
            step: 0,
        }
    }
}
impl Route {
    pub fn direct(&mut self, p: V) {
        self.step = 0;
        self.len = 1;
        self.points[0] = p;
    }
    pub fn point(&mut self, graph: &Graph, p: V) -> V {
        while self.step + 1 < self.len
            && (p.dist(self.points[self.step]) < 0.3
                || graph.visible(p, self.points[self.step + 1]))
        {
            self.step += 1
        }
        self.points[self.step]
    }
    pub fn remaining(&self) -> f64 {
        self.points[self.step..self.len]
            .windows(2)
            .map(|x| x[0].dist(x[1]))
            .sum()
    }
}
impl Graph {
    pub fn new(field: &Field, r: f64) -> Self {
        let mut nodes = vec![];
        for o in &field.solids {
            for k in 0..10 {
                let (sn, cs) = (k as f64 * std::f64::consts::PI / 5.).sin_cos();
                let p = o.p + v(cs, sn) * (o.r + r + 0.14);
                if field.clear(p, r) {
                    nodes.push(p)
                }
            }
        }
        let n = nodes.len();
        assert!(n <= 256);
        let mut g = Self {
            nodes,
            solids: field
                .solids
                .iter()
                .map(|o| Circle { p: o.p, r: o.r + r })
                .collect(),
            cost: vec![f64::INFINITY; n * n],
            next: vec![0; n * n],
        };
        for i in 0..n {
            for j in 0..n {
                if g.visible(g.nodes[i], g.nodes[j]) {
                    g.cost[i * n + j] = g.nodes[i].dist(g.nodes[j]);
                    g.next[i * n + j] = j
                }
            }
        }
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    let d = g.cost[i * n + k] + g.cost[k * n + j];
                    if d < g.cost[i * n + j] - 1e-9 {
                        g.cost[i * n + j] = d;
                        g.next[i * n + j] = g.next[i * n + k]
                    }
                }
            }
        }
        g
    }
    pub fn visible(&self, a: V, b: V) -> bool {
        let d = b - a;
        let l = d.sq();
        self.solids.iter().all(|o| {
            let rel = o.p - a;
            let u = if l > 0. {
                (rel.dot(d) / l).clamp(0., 1.)
            } else {
                0.
            };
            (rel - d * u).sq() >= rel.sq().min(o.r * o.r) - 0.012
        })
    }
    pub fn route(&self, start: V, end: V, out: &mut Route) {
        out.direct(end);
        if self.visible(start, end) {
            return;
        }
        let n = self.nodes.len();
        // Sight lines cost far more than distances, so test one only where it could shorten the best
        // route. Nodes are tried in the same order as before and give the same route.
        let mut tail = [0.; 256];
        for (t, p) in tail.iter_mut().zip(&self.nodes) {
            *t = p.dist(end)
        }
        let mut sees: [Option<bool>; 256] = [None; 256];
        let (mut best, mut a, mut b) = (f64::INFINITY, 0, 0);
        for (i, &p) in self.nodes.iter().enumerate() {
            let d = start.dist(p);
            // No route through this node is shorter than two straight lines. The margin covers rounding.
            if d + tail[i] >= best + 1e-6 || !self.visible(start, p) {
                continue;
            }
            for (j, &between) in self.cost[i * n..(i + 1) * n].iter().enumerate() {
                let cost = d + between + tail[j];
                if cost < best {
                    let q = self.nodes[j];
                    if *sees[j].get_or_insert_with(|| self.visible(q, end) || self.visible(end, q)) {
                        best = cost;
                        a = i;
                        b = j
                    }
                }
            }
        }
        if !best.is_finite() {
            return;
        }
        out.len = 0;
        loop {
            if out.len >= 63 {
                out.direct(end);
                return;
            }
            out.points[out.len] = self.nodes[a];
            out.len += 1;
            if a == b {
                break;
            }
            a = self.next[a * n + b]
        }
        out.points[out.len] = end;
        out.len += 1;
    }
}
#[cfg(test)]
mod route_tests {
    use super::*;
    use crate::Random;
    /// The search as it was before sight lines became lazy.
    fn reference(g: &Graph, start: V, end: V, out: &mut Route) {
        out.direct(end);
        if g.visible(start, end) {
            return;
        }
        let n = g.nodes.len();
        let mut to = [(0, 0.); 256];
        let mut count = 0;
        for (i, &p) in g.nodes.iter().enumerate() {
            if g.visible(p, end) || g.visible(end, p) {
                to[count] = (i, p.dist(end));
                count += 1
            }
        }
        let (mut best, mut a, mut b) = (f64::INFINITY, 0, 0);
        for (i, &p) in g.nodes.iter().enumerate() {
            if !g.visible(start, p) {
                continue;
            }
            let d = start.dist(p);
            for &(j, tail) in &to[..count] {
                let cost = d + g.cost[i * n + j] + tail;
                if cost < best {
                    best = cost;
                    a = i;
                    b = j
                }
            }
        }
        if !best.is_finite() {
            return;
        }
        out.len = 0;
        loop {
            if out.len >= 63 {
                out.direct(end);
                return;
            }
            out.points[out.len] = g.nodes[a];
            out.len += 1;
            if a == b {
                break;
            }
            a = g.next[a * n + b]
        }
        out.points[out.len] = end;
        out.len += 1;
    }
    #[test]
    fn lazy_route_is_the_same_route() {
        let mut r = Random(5);
        let mut bent = 0;
        for _ in 0..12 {
            let size = v(16., 8.);
            let solids = (0..9)
                .map(|_| Circle { p: v(16. * r.draw(), 8. * r.draw()), r: 0.2 + 0.7 * r.draw() })
                .collect();
            let g = Graph::new(&Field { size, solids }, 0.45);
            for _ in 0..1500 {
                let mut p = || v(16. * r.draw(), 8. * r.draw());
                let (start, end) = (p(), p());
                let (mut x, mut y) = (Route::default(), Route::default());
                g.route(start, end, &mut x);
                reference(&g, start, end, &mut y);
                assert_eq!((x.len, x.step), (y.len, y.step));
                assert_eq!(x.points[..x.len], y.points[..y.len]);
                bent += (x.len > 2) as u32;
            }
        }
        assert!(bent > 100, "too few routes with several corners: {bent}");
    }
}
