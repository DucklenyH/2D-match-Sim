use super::*;
#[derive(Clone, Copy, Default)]
pub struct Driver {
    pub b: Body,
    pub fixed: bool,
    pub guessed: bool,
    pub ignore: bool,
    pub priority: i32,
}
const T: [f64; 6] = [0.084, 0.204, 0.36, 0.564, 0.84, 1.2];
const WEIGHT: [f64; 6] = [1.2545, 1.1895, 1.105, 0.9945, 0.845, 0.65];
const TURNS: [(f64, f64); 8] = [
    (0.984807753012208, 0.17364817766693033),
    (0.9396926207859084, 0.3420201433256687),
    (0.848048096156426, 0.5299192642332049),
    (0.6946583704589974, 0.7193398003386511),
    (0.46947156278589086, 0.8829475928589269),
    (0.17364817766693041, 0.984807753012208),
    (-0.1736481776669303, 0.984807753012208),
    (-0.6427876096865394, 0.766044443118978),
];

#[derive(Clone, Copy, Default)]
struct Path {
    start: V,
    to: V,
    delta: V,
    ramp: f64,
    limit: f64,
}
impl Path {
    #[inline(always)]
    fn new(a: V, b: V, accel: f64, limit: f64) -> Self {
        Self {
            start: a,
            to: b,
            delta: b - a,
            ramp: a.dist(b) / accel,
            limit,
        }
    }
    /// `new` where the distance is already known.
    #[inline(always)]
    fn over(a: V, b: V, distance: f64, accel: f64, limit: f64) -> Self {
        Self { start: a, to: b, delta: b - a, ramp: distance / accel, limit }
    }
    #[inline(always)]
    fn at(self, t: f64) -> V {
        let p = if t < self.ramp {
            self.start * t + self.delta * (0.5 * t * t / self.ramp)
        } else {
            self.to * t - self.delta * (0.5 * self.ramp)
        };
        if self.limit < 1e8 {
            p.cap(self.limit)
        } else {
            p
        }
    }
    /// The same as `at` for every time in `T`.
    #[inline(always)]
    fn track(self) -> Track {
        let mut out = Track::default();
        for (k, t) in T.into_iter().enumerate() {
            let early = 0.5 * t * t / self.ramp;
            let late = 0.5 * self.ramp;
            let (a, b) = (
                self.start * t + self.delta * early,
                self.to * t - self.delta * late,
            );
            out.x[k] = if t < self.ramp { a.x } else { b.x };
            out.y[k] = if t < self.ramp { a.y } else { b.y };
        }
        if self.limit < 1e8 {
            for k in 0..6 {
                let p = v(out.x[k], out.y[k]).cap(self.limit);
                (out.x[k], out.y[k]) = (p.x, p.y)
            }
        }
        out
    }
}
/// Positions at the times `T`, stored by coordinate so that the compiler can
/// compute several at once.
#[derive(Clone, Copy, Default)]
struct Track {
    x: [f64; 6],
    y: [f64; 6],
}
#[derive(Clone, Copy, Default)]
struct Near {
    p: V,
    d: f64,
    r: f64,
    m: f64,
    pace: f64,
    yields: bool,
    points: Track,
    approach: f64,
}
fn priority(a: Driver, b: Driver, first: bool) -> bool {
    if a.priority != b.priority {
        return a.priority > b.priority;
    }
    let (a, b) = (a.b, b.b);
    match (a.goal, b.goal) {
        (Some(x), Some(y)) => {
            let space = a.r + b.r + 0.3;
            let on = a.p.dist(y) < space;
            if on != (b.p.dist(x) < space) {
                return on;
            }
            let gap = a.p.dist(x) - b.p.dist(y);
            if gap.abs() > 1e-6 {
                return gap < 0.;
            }
        }
        (Some(_), None) => return true,
        (None, Some(_)) => return false,
        _ => {}
    }
    first
}
struct Forecast {
    near: [Near; 5],
    count: usize,
    patience: [f64; 6],
}
impl Forecast {
    // Each displacement is a convex blend of the old and desired velocities,
    // times t (possibly shortened by stopping). Reject a separating projection.
    #[inline(never)]
    fn cost(&self, path: Path, budget: f64) -> (f64, usize) {
        let mut total = 0.;
        let mut worst = 0.;
        let mut blocker = 0;
        let me = path.track();
        for (id, o) in self.near[..self.count].iter().enumerate() {
            let wide = o.r + o.m;
            if o.d > wide && path.start.dot(o.p).max(path.to.dot(o.p)).max(0.) < o.approach {
                continue;
            }
            // Relative position now and at each time, then the closest approach
            // on the straight line between two of them.
            let (mut x, mut y) = ([o.p.x; 7], [o.p.y; 7]);
            for k in 0..6 {
                x[k + 1] = o.points.x[k] - me.x[k];
                y[k + 1] = o.points.y[k] - me.y[k];
            }
            let mut near = [0.; 6];
            for k in 0..6 {
                let from = v(x[k], y[k]);
                let e = v(x[k + 1], y[k + 1]) - from;
                let ee = e.sq();
                let u = (-from.dot(e) / ee).clamp(0., 1.);
                near[k] = (from + e * if ee > 1e-12 { u } else { 0. }).sq();
            }
            if o.d >= wide && near.iter().fold(f64::INFINITY, |a, &b| a.min(b)) >= wide * wide {
                continue;
            }
            let mut cost = 0.;
            for k in 0..6 {
                let dd = near[k];
                if dd < wide * wide {
                    let d = dd.sqrt();
                    let mut c = (1.6 * (wide - d) / o.m).min(1.6);
                    if d < o.r {
                        c += 6. + 7. * (o.r - d) / o.r
                    }
                    c *= WEIGHT[k];
                    if o.yields {
                        c *= self.patience[k]
                    }
                    if c > cost {
                        cost = c;
                        if total + cost > budget {
                            return (total + cost, blocker);
                        }
                    }
                }
                if k == 1 && o.d < wide {
                    cost += if o.d < o.r { 7. } else { 6.5 } * (wide - v(x[2], y[2]).len()).max(0.)
                        / (o.m + 0.1)
                }
            }
            if cost > worst {
                worst = cost;
                blocker = id
            }
            total += cost;
            if total > budget {
                break;
            }
        }
        (total, blocker)
    }
}
pub fn steer(i: usize, drivers: &[Driver; 6], field: &Field, dt: f64, margin: f64) -> V {
    steer_in(i, drivers, |p, r| field.clear(p, r), dt, margin)
}
/// The same with the game's own test of whether a robot of radius `r` fits at a place. For walls `Field` cannot
/// describe, obstacles that only stop some robots, and lines that this robot may not cross now.
pub fn steer_in(
    i: usize,
    drivers: &[Driver; 6],
    clear: impl Fn(V, f64) -> bool,
    dt: f64,
    margin: f64,
) -> V {
    let me = drivers[i];
    let a = me.b;
    let top = a.speed;
    let reachable = |w: V| a.vel + (w - a.vel).cap(a.accel * dt);
    let mut want = a.want;
    let mut f = Forecast {
        near: [Near::default(); 5],
        count: 0,
        patience: [1.; 6],
    };
    let my_reach = top.max(a.vel.len()) * 1.2;
    let goal_dist = a.goal.map_or(1e9, |g| g.dist(a.p));
    let mut holding = false;
    for (j, &o) in drivers.iter().enumerate() {
        if i == j || o.ignore {
            continue;
        }
        let b = o.b;
        let p = b.p - a.p;
        let r = a.r + b.r;
        let d = p.len();
        let pace = if o.fixed { 0. } else { b.vel.len() };
        let reach = if o.fixed { 0. } else { b.speed.max(pace) * 1.2 };
        if d > r + margin + my_reach + reach {
            continue;
        }
        let yields = !o.fixed && priority(me, o, i < j);
        let mut m = margin;
        if let Some(g) = a.goal {
            let og = b.p.dist(g);
            if og >= r && pace < 0.3 {
                m = m.min((0.6 * (og - r)).max(0.01))
            }
            let taken = og < r - 1e-3 && (o.fixed || !yields && pace < 0.5);
            let contested = !o.fixed && !yields && b.goal.is_some_and(|x| x.dist(g) < r - 1e-3);
            if taken || contested {
                let free = if taken { d } else { goal_dist } - r - margin - 0.15;
                want = want.cap((1.4 * a.accel * free.max(0.)).sqrt());
                holding = true;
            }
        }
        let vel = if o.fixed { V::ZERO } else { b.vel };
        let mut target = if o.fixed || yields || o.guessed {
            vel
        } else {
            b.want
        };
        let mut limit = 1e9;
        if let Some(g) = b.goal {
            let h = g - b.p;
            if !o.fixed && o.guessed && !yields && h.len() > 0.2 && vel.sq() < 0.25 {
                target = h.unit() * b.speed.min((1.5 * b.accel * h.len()).sqrt())
            }
            if target.dot(h) > 0.9 * h.len() * target.len() {
                limit = h.len()
            }
        }
        let approach = (d - r - m - 1e-10) * d / 1.2 + vel.dot(p).min(target.dot(p)).min(0.);
        if approach > my_reach * d / 1.2 && want.sq() <= top * top {
            continue;
        }
        let path = Path::new(vel, target, b.accel, limit);
        let mut points = path.track();
        for k in 0..6 {
            points.x[k] += p.x;
            points.y[k] += p.y;
        }
        let mut slot = f.count;
        while slot > 0 && f.near[slot - 1].d > d {
            f.near[slot] = f.near[slot - 1];
            slot -= 1
        }
        f.near[slot] = Near {
            p,
            d,
            r,
            m,
            pace,
            yields,
            approach,
            points,
        };
        f.count += 1;
    }
    if f.count == 0 {
        return reachable(want);
    }
    let scale = (2. * a.r / a.accel).sqrt();
    f.patience = T.map(|t| 1. - 0.95 * ((t - 1.5 * scale) / (0.2 * scale)).clamp(0., 1.));
    let w = want.len();
    let limit = if w > 1e-9
        && a.goal
            .is_some_and(|g| want.dot(g - a.p) > 0.9 * w * goal_dist)
    {
        goal_dist
    } else {
        1e9
    };
    let (mut best, blocker) = f.cost(Path::new(a.vel, want, a.accel, limit), 1e9);
    if best < 1e-9 {
        return reachable(want);
    }
    f.near[..=blocker].rotate_right(1);
    let b = f.near[0];
    let pace = b.pace / (0.5 * top);
    let idle = if holding {
        0.
    } else {
        0.1 + (1. - pace).max(0.)
    };
    let quick = if holding || pace > 0.2 {
        top
    } else {
        top.min(w.max(1.))
    };
    let dir = if w > 1e-6 {
        want.unit()
    } else if b.d > 1e-9 {
        b.p * (-1. / b.d)
    } else {
        v(if a.side == 0 { 1. } else { -1. }, 0.)
    };
    let mut hand = dir.cross(a.vel);
    if hand.abs() < 1e-6 {
        hand = -dir.cross(b.p)
    }
    if hand.abs() < 1e-6 {
        hand = dir.cross(a.goal.unwrap_or(a.p) - a.p)
    }
    hand = if hand.abs() < 1e-6 {
        if a.side == 0 { 1. } else { -1. }
    } else {
        hand.signum()
    };
    let r = if clear(a.p, a.r) {
        a.r
    } else {
        a.r * 0.9
    };
    let solid = clear(a.p, r);
    best += 0.12 * want.dist(a.vel) / top;
    let mut choice = want;
    for n in 0..18 {
        for ring in 0..3 {
            let speed = quick * [1., 0.55, 0.25][ring];
            let candidate = match n {
                0 => want * [0.7, 0.4, 0.][ring],
                1 => dir * (-speed),
                _ => {
                    let (c, s) = TURNS[(n - 2) / 2];
                    dir * (c * speed)
                        + dir.perp() * (if n % 2 == 0 { hand } else { -hand } * s * speed)
                }
            };
            let along = candidate.dot(dir) - w;
            let mut cost = (if along < 0. { -along } else { 1.05 * along })
                + 0.65 * candidate.cross(dir).abs();
            if cost >= best * top {
                continue;
            }
            let turn = candidate.dist(a.vel);
            cost = (cost + idle * (w - candidate.len()).max(0.) + 0.12 * turn) / top;
            if cost >= best - 1e-9 {
                continue;
            }
            let path = Path::over(a.vel, candidate, turn, a.accel, if n == 0 { limit } else { 1e9 });
            cost += f.cost(path, best - cost).0;
            if cost >= best - 1e-9 {
                continue;
            }
            if solid && n != 0 {
                for (t, penalty) in [(0.14, 6.), (0.32, 3.5), (0.6, 1.)] {
                    if !clear(a.p + path.at(t), r) {
                        cost += penalty;
                        break;
                    }
                }
            }
            if cost < best - 1e-9 {
                best = cost;
                choice = candidate
            }
        }
    }
    reachable(choice)
}
