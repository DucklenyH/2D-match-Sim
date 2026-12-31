use crate::{coach, control, field::*};
use serde::{Deserialize, Serialize};
use sim_core::{discovery::Policy, traffic::*, *};

pub const DT: f64 = 0.05;
pub const STEPS: usize = 2700;
pub const AUTO: f64 = 15.;
pub const END: f64 = 115.;
pub const LAST: f64 = 135.;
pub const POUR_BY: f64 = 75.;
/// Longest gap between two decisions of a coached alliance, in steps (0.5 s).
pub const COACH_TICKS: usize = 10;
pub const CAP: [usize; 3] = [6, 4, 2];
pub const A: usize = 21;
pub const NAMES: [&str; A] = [
    "pre_ball", "pre_elec", "floor_ball", "box_ball", "low", "mid", "high", "floor_elec", "box_elec", "own_tank",
    "bonus_tank", "enemy_tank", "reserve", "throw", "shadow", "wait", "pour", "feed", "human_wait", "press",
    "button_wait",
];
pub const PRE_BALL: usize = 0;
pub const PRE_ELEC: usize = 1;
pub const FLOOR_BALL: usize = 2;
pub const BOX_BALL: usize = 3;
pub const LOW: usize = 4;
pub const HIGH: usize = 6;
pub const FLOOR_ELEC: usize = 7;
pub const BOX_ELEC: usize = 8;
pub const OWN_TANK: usize = 9;
pub const BONUS_TANK: usize = 10;
pub const ENEMY_TANK: usize = 11;
pub const RESERVE: usize = 12;
pub const THROW: usize = 13;
pub const SHADOW: usize = 14;
pub const WAIT: usize = 15;
pub const POUR: usize = 16;
pub const FEED: usize = 17;
pub const HUMAN_WAIT: usize = 18;
pub const PRESS: usize = 19;
pub const BUTTON_WAIT: usize = 20;

#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub drain: f64,
    pub feed: f64,
    pub pour: f64,
    pub corral_own: bool,
    pub auto_stays: bool,
    pub sabotage: bool,
    pub cap: f64,
    pub dunk: f64,
    pub throws: bool,
    pub record: bool,
    /// Actions switched off for the red or blue alliance, for ablations.
    pub off: [u32; 2],
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            drain: 8., feed: 1.8, pour: 2.5, corral_own: false, auto_stays: false, sabotage: true, cap: 1., dunk: 1.,
            throws: true, record: false, off: [0; 2],
        }
    }
}
#[derive(Clone, Copy)]
pub struct Spec {
    pub name: &'static str,
    pub speed: f64,
    pub accel: f64,
    pub pick: f64,
    pub dunk: [f64; 3],
    pub hit: [f64; 3],
    pub cap: f64,
    pub intake: f64,
    pub dump: f64,
    pub shot: f64,
    pub throw: bool,
}
const fn spec(
    name: &'static str, speed: f64, accel: f64, pick: f64, dunk: [f64; 3], hit: [f64; 3], cap: f64, intake: f64,
    dump: f64, shot: f64, throw: bool,
) -> Spec {
    Spec { name, speed, accel, pick, dunk, hit, cap, intake, dump, shot, throw }
}
pub const ROSTER: [Spec; 8] = [
    spec("All-round", 4.2, 6., 0.45, [1.0, 1.1, 1.5], [0.95, 0.94, 0.91], 70., 18., 18., 0., false),
    spec("Fast dunker", 4.5, 7., 0.4, [0.9, 1.0, 1.3], [0.96, 0.95, 0.93], 50., 14., 14., 0., false),
    spec("Big hopper", 4.0, 5.5, 0.55, [1.1, 1.2, 1.7], [0.94, 0.92, 0.88], 90., 22., 25., 0., false),
    spec("Shooter", 4.1, 6., 0.5, [1.0, 1.2, 1.6], [0.94, 0.93, 0.9], 65., 18., 15., 12., true),
    spec("Passer", 4.0, 6., 0.45, [1.1, 1.2, 1.7], [0.93, 0.92, 0.88], 55., 15., 14., 8., true),
    spec("Slow hopper", 3.6, 5., 0.6, [1.2, 1.4, 1.9], [0.93, 0.9, 0.86], 90., 20., 22., 0., false),
    spec("Mid dunker", 3.8, 5., 0.7, [1.2, 1.4, 1.9], [0.92, 0.9, 0.85], 50., 12., 12., 0., false),
    spec("Mid tank", 3.7, 5., 0.8, [1.3, 1.5, 2.2], [0.9, 0.88, 0.82], 65., 15., 16., 0., false),
];
pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
/// Six different robots, two of the first six and one other on each side.
pub fn roster(seed: u32) -> [usize; 6] {
    let mut r = Random(hash(seed ^ 0x51ed));
    let mut top: Vec<usize> = (0..6).collect();
    let mut out = [0; 6];
    for i in [0, 1, 3, 4] {
        out[i] = top.swap_remove(r.index(top.len()));
    }
    top.extend([6, 7]);
    for i in [2, 5] {
        out[i] = top.swap_remove(r.index(top.len()));
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Floor,
    Flight(f64),
    Held(usize),
    Hoop(usize, usize),
    Human(usize, f64, f64),
}
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub at: At,
    pub p: V,
    pub vel: V,
}
#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub act: usize,
    pub id: usize,
    pub p: V,
}
pub struct Bot {
    pub k: Spec,
    pub b: Body,
    pub ball: Option<usize>,
    pub elec: usize,
    pub job: Job,
    pub work: f64,
    pub think: f64,
    pub last: usize,
    pub exited: bool,
    pub auto_zone: usize,
    pub form: f64,
    dead: (f64, f64),
    stall: f64,
    pub flow: f64,
    route: Route,
    routed: (usize, V),
    mark: (V, f64),
    /// Action and target of a blocked approach, and the time until which it is discouraged.
    pub avoid: (usize, usize, f64),
    steer: V,
    queue: bool,
    pin: f64,
    pub back: f64,
    rng: Random,
}
#[derive(Clone, Default)]
pub struct Human {
    pub elec: usize,
    pub act: usize,
    pub until: f64,
    pub busy: bool,
    pub think: f64,
    rng: Random,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Stats {
    pub auto_hoop: f64,
    pub auto_tank: f64,
    pub exit: f64,
    pub hoop: f64,
    pub bonus: f64,
    pub end_tank: f64,
    pub stacks: f64,
    pub foul: f64,
    pub clears: f64,
    pub forced_clears: f64,
    pub lost_to_clear: f64,
    pub bonuses: f64,
    pub dunks: [f64; 3],
    pub stolen_elec: f64,
    pub start: Vec<f64>,
    pub done: Vec<f64>,
    pub contact: f64,
    pub partner: f64,
    pub stopped: f64,
    pub waiting: f64,
    pub longest_stop: f64,
    pub reserve_end: f64,
    pub hopper_end: f64,
}
#[derive(Clone, Copy)]
pub struct Candidate {
    pub act: usize,
    pub id: usize,
    pub p: V,
    pub qty: f64,
    pub x: [f64; control::F],
}
pub enum Brain<'a> {
    Learned(&'a Policy),
    Manual,
    /// Manual but its named action weights replaced, for tactic comparisons.
    Tuned(&'a control::Tactic),
    /// One decision for the whole alliance: joint if true, else independent choices from the same snapshot.
    Coach(&'a Policy, bool),
    /// The manual controller through the coach's snapshot and cadence.
    PublicManual,
}
/// What a coach may not know about an opposing robot. Swapped out of the world while it decides.
struct Private {
    b: Body,
    ball: Option<usize>,
    elec: usize,
    job: Job,
    work: f64,
    think: f64,
    last: usize,
    auto_zone: usize,
    form: f64,
    flow: f64,
    back: f64,
    avoid: (usize, usize, f64),
}
impl Private {
    fn swap(&mut self, b: &mut Bot) {
        use std::mem::swap;
        swap(&mut self.b, &mut b.b);
        swap(&mut self.ball, &mut b.ball);
        swap(&mut self.elec, &mut b.elec);
        swap(&mut self.job, &mut b.job);
        swap(&mut self.work, &mut b.work);
        swap(&mut self.think, &mut b.think);
        swap(&mut self.last, &mut b.last);
        swap(&mut self.auto_zone, &mut b.auto_zone);
        swap(&mut self.form, &mut b.form);
        swap(&mut self.flow, &mut b.flow);
        swap(&mut self.back, &mut b.back);
        swap(&mut self.avoid, &mut b.avoid);
    }
}
struct Hidden {
    bots: [Private; 3],
    human: Human,
    start: Vec<f64>,
    balls: Option<Vec<Ball>>,
}
pub struct World<'a> {
    pub t: f64,
    pub tick: usize,
    pub rules: Rules,
    pub bots: [Bot; 6],
    pub balls: Vec<Ball>,
    pub cells: Vec<u16>,
    pub blocks: [usize; BLOCKS],
    pub human: [Human; 2],
    pub tank: [usize; 2],
    pub drain: [usize; 2],
    pub sink: usize,
    pub bonus: [usize; 2],
    earned: usize,
    pub active: [f64; 2],
    pub stats: [Stats; 2],
    pub brain: [Brain<'a>; 2],
    pub log: Vec<String>,
    touch: [[f64; 6]; 6],
    flow: [f64; 2],
    rng: Random,
    button: [f64; 2],
    stop: [f64; 6],
    pool: Vec<Candidate>,
    pub base: [f64; control::F],
    pub stacks: [[usize; 3]; 2],
    /// Synchronized alliance decisions made in play. Preload choices are not counted.
    pub coach_steps: [usize; 2],
    due: [usize; 2],
    wake: [bool; 2],
    /// Tie draws of each coach, apart from all referee randomness.
    tie: [Random; 2],
}
impl Bot {
    #[cfg(test)]
    pub fn stop_for_test(&mut self) {
        self.dead = (0., 1e9);
        self.b.vel = V::ZERO
    }
}
fn gauss(r: &mut Random) -> f64 {
    (r.draw() + r.draw() + r.draw() + r.draw() - 2.) * 1.732
}
impl<'a> World<'a> {
    pub fn new(robots: [usize; 6], brain: [Brain<'a>; 2], seed: u32, rules: Rules) -> Self {
        let mut balls: Vec<Ball> = (0..20)
            .map(|i| Ball {
                at: At::Floor,
                p: v(BONUS.x + (i as f64 - 9.5 + if i < 10 { -0.5 } else { 0.5 }) * 0.762, BONUS.y),
                vel: V::ZERO,
            })
            .collect();
        for s in 0..2 {
            for _ in 0..5 {
                balls.push(Ball { at: At::Human(s, 0., 1e9), p: w(s, BOX), vel: V::ZERO })
            }
        }
        let bots = std::array::from_fn(|i| {
            let mut rng = Random(hash(seed.wrapping_mul(31).wrapping_add(i as u32 * 7919 + 1)));
            let mut k = ROSTER[robots[i]];
            k.cap = (k.cap * rules.cap).round();
            k.hit = k.hit.map(|h| (h * rules.dunk).min(0.99));
            k.throw &= rules.throws;
            let form = 0.93 + 0.14 * rng.draw();
            let at = 15. + 110. * rng.draw();
            let dead = if rng.draw() < 0.03 { (at, at + 10. + 15. * rng.draw()) } else { (1e9, 1e9) };
            Bot {
                k,
                b: Body { p: w(i / 3, V::ZERO), r: R, speed: k.speed, accel: k.accel, side: i / 3, driving: true, ..Body::default() },
                ball: None,
                elec: 0,
                job: Job { act: WAIT, id: 9, p: w(i / 3, V::ZERO) },
                work: 0.,
                think: 0.,
                last: WAIT,
                exited: false,
                auto_zone: 0,
                form,
                dead,
                stall: 0.,
                flow: 0.,
                route: Route::default(),
                routed: (0, v(-9., -9.)),
                mark: (V::ZERO, 0.),
                avoid: (99, 0, 0.),
                steer: V::ZERO,
                queue: false,
                pin: 0.,
                back: 0.,
                rng,
            }
        });
        let stat = Stats { start: vec![0.; A], done: vec![0.; A], ..Stats::default() };
        let mut g = World {
            t: 0.,
            tick: 0,
            rules,
            bots,
            balls,
            cells: vec![0; NX * NY],
            blocks: [0; BLOCKS],
            human: std::array::from_fn(|s| Human {
                elec: 250,
                act: HUMAN_WAIT,
                rng: Random(hash(seed ^ (0xabc0 + s as u32))),
                ..Human::default()
            }),
            tank: [0; 2],
            drain: [0; 2],
            sink: 0,
            bonus: [0; 2],
            earned: 0,
            active: [0.; 2],
            stats: [stat.clone(), stat],
            brain,
            log: vec![],
            touch: [[9.; 6]; 6],
            flow: [0.; 2],
            rng: Random(hash(seed ^ 0x99a1)),
            button: [AUTO; 2],
            stop: [0.; 6],
            pool: Vec::with_capacity(96),
            base: [0.; control::F],
            stacks: [[0; 3]; 2],
            coach_steps: [0; 2],
            due: [0; 2],
            wake: [true; 2],
            tie: std::array::from_fn(|s| Random(hash(seed ^ (0x7c0a00 + s as u32)))),
        };
        for i in 0..6 {
            g.preload(i)
        }
        g
    }
    pub fn score(&self) -> [f64; 2] {
        [0, 1].map(|s| {
            let k = &self.stats[s];
            k.auto_hoop + k.auto_tank + k.exit + k.hoop + k.bonus + k.end_tank + k.stacks + k.foul
        })
    }
    pub fn note(&mut self, s: impl FnOnce() -> String) {
        if self.rules.record {
            let line = format!("{:6.2} {}", self.t, s());
            self.log.push(line)
        }
    }
    pub fn stack(&self, side: usize) -> [usize; 3] {
        let mut n = [0; 3];
        for b in &self.balls {
            if let At::Hoop(s, k) = b.at {
                if s == side {
                    n[k] += 1
                }
            }
        }
        n
    }
    pub fn auto(&self) -> bool {
        self.t < AUTO - 1e-9
    }
    pub fn endgame(&self) -> bool {
        self.t >= END - 1e-9
    }
    /// Does a dunk in this hoop count now?
    pub fn counts(&self, side: usize, k: usize) -> bool {
        let n = self.stack(side);
        self.auto() || n[k] < CAP[k] && (k < 2 || n[0] == CAP[0] && n[1] == CAP[1])
    }
    pub fn hoop_points(&self, k: usize) -> f64 {
        if self.auto() { [3., 8., 12.][k] } else { [2., 5., 8.][k] }
    }
    pub fn choose(&mut self, side: usize, keep: Option<(usize, usize)>, avoid: Option<(usize, usize)>, rng: &mut Random) -> Candidate {
        let mut pool = std::mem::take(&mut self.pool);
        let kind: [f64; A] = std::array::from_fn(|_| rng.draw() * 1e-3);
        let off = self.rules.off[side];
        if pool.iter().any(|c| off >> c.act & 1 == 0) {
            pool.retain(|c| off >> c.act & 1 == 0)
        }
        let mut best = (f64::NEG_INFINITY, 0);
        for (n, c) in pool.iter().enumerate() {
            let mut s = match &self.brain[side] {
                Brain::Learned(p) => p.score(c.act, &c.x),
                Brain::Manual => control::manual(self, side, c, &control::Tactic::default()),
                Brain::Tuned(t) => control::manual(self, side, c, t),
                Brain::Coach(..) | Brain::PublicManual => unreachable!("a coached alliance decides together"),
            };
            s += kind[c.act] + rng.draw() * 1e-4;
            if keep == Some((c.act, c.id)) {
                s += 0.1
            }
            if avoid == Some((c.act, c.id)) {
                s -= 0.5
            }
            if s > best.0 {
                best = (s, n)
            }
        }
        let c = pool[best.1];
        pool.clear();
        self.pool = pool;
        c
    }
    fn preload(&mut self, i: usize) {
        let side = i / 3;
        // Neither alliance learns the other's setup, whichever is resolved first.
        let hidden = if self.coached(side) { Some(self.hide(side, true)) } else { None };
        control::observe(self, side);
        let ball =(0..30).find(|&b| matches!(self.balls[b].at, At::Human(s, _, _) if s == side));
        for zone in 0..2 {
            let used = (side * 3..i).filter(|&j| self.bots[j].auto_zone == zone).count();
            let p = if zone == 0 {
                [DOCK[2], DOCK[0], DOCK[1]][used]
            } else {
                [v(1.85, 6.33), v(0.7, 6.33), v(1.75, 7.6)][used]
            };
            let q = if zone == 0 { 1. } else { -1. };
            if ball.is_some() {
                control::add(self, i, PRE_BALL, zone, w(side, p), q)
            }
            if self.human[side].elec >= 50 && self.bots[i].k.cap >= 50. {
                control::add(self, i, PRE_ELEC, zone, w(side, p), q)
            }
        }
        if self.pool.is_empty() {
            control::add(self, i, PRE_BALL, 0, w(side, DOCK[0]), 0.)
        }
        let c = if let Some(h) = hidden {
            let c = self.coach_preload(i);
            self.show(side, h);
            c
        } else {
            let mut rng = self.bots[i].rng;
            let c = self.choose(side, None, None, &mut rng);
            self.bots[i].rng = rng;
            c
        };
        self.stats[side].start[c.act] += 1.;
        let b = &mut self.bots[i];
        b.b.p = c.p;
        b.mark = (c.p, 0.);
        b.auto_zone = c.id;
        b.job = Job { act: c.act, id: c.id, p: c.p };
        b.last = c.act;
        if c.act == PRE_BALL {
            if let Some(n) = ball {
                self.balls[n].at = At::Held(i);
                b.ball = Some(n)
            }
        } else {
            b.elec = 50;
            self.human[side].elec -= 50
        }
        self.note(|| format!("R{i} {} zone {}", NAMES[c.act], c.id));
    }
    pub fn push(&mut self, c: Candidate) {
        self.pool.push(c)
    }
    fn think(&mut self, i: usize) {
        let side = i / 3;
        control::robot_candidates(self, i);
        let b = &self.bots[i];
        let keep = Some((b.job.act, b.job.id));
        let avoid = (b.avoid.2 > self.t).then_some((b.avoid.0, b.avoid.1));
        let mut rng = b.rng;
        let c = self.choose(side, keep, avoid, &mut rng);
        self.bots[i].rng = rng;
        self.order(i, c)
    }
    fn coached(&self, side: usize) -> bool {
        matches!(self.brain[side], Brain::Coach(..) | Brain::PublicManual)
    }
    /// Robot switched off by a breakdown now.
    pub fn down(&self, i: usize) -> bool {
        self.t >= self.bots[i].dead.0 && self.t < self.bots[i].dead.1
    }
    /// Robot in the middle of work that cannot be interrupted.
    fn locked(&self, i: usize) -> bool {
        self.bots[i].work > 0. && matches!(self.bots[i].job.act, FLOOR_BALL | LOW..=HIGH | THROW)
    }
    /// Remove the opponent's intentions and hopper loads while `side` decides. Before the match also its robots and preloads.
    fn hide(&mut self, side: usize, setup: bool) -> Hidden {
        let o = 1 - side;
        let bots = std::array::from_fn(|k| {
            let b = &mut self.bots[o * 3 + k];
            let mut body = Body { goal: None, want: b.b.vel, ..b.b };
            if setup {
                body.p = w(o, V::ZERO)
            }
            let mut h = Private {
                b: body,
                ball: if setup { None } else { b.ball },
                elec: 0,
                job: Job { act: WAIT, id: 9, p: body.p },
                work: 0.,
                think: 0.,
                last: WAIT,
                auto_zone: if setup { 0 } else { b.auto_zone },
                form: 1.,
                flow: 0.,
                back: 0.,
                avoid: (99, 0, 0.),
            };
            h.swap(b);
            h
        });
        let elec = if setup { 250 } else { self.human[o].elec };
        let human = std::mem::replace(&mut self.human[o], Human { elec, act: HUMAN_WAIT, ..Human::default() });
        let start = std::mem::take(&mut self.stats[o].start);
        let balls = setup.then(|| self.balls.clone());
        if setup {
            for b in &mut self.balls {
                if matches!(b.at, At::Held(i) if i / 3 == o) {
                    b.at = At::Human(o, 0., 1e9)
                }
            }
        }
        Hidden { bots, human, start, balls }
    }
    fn show(&mut self, side: usize, h: Hidden) {
        let o = 1 - side;
        for (k, mut p) in h.bots.into_iter().enumerate() {
            p.swap(&mut self.bots[o * 3 + k])
        }
        self.human[o] = h.human;
        self.stats[o].start = h.start;
        if let Some(b) = h.balls {
            self.balls = b
        }
    }
    /// The gathered candidates, less those switched off for an ablation.
    fn options(&mut self, side: usize) -> Vec<Candidate> {
        let off = self.rules.off[side];
        if self.pool.iter().any(|c| off >> c.act & 1 == 0) {
            self.pool.retain(|c| off >> c.act & 1 == 0)
        }
        let list = self.pool.clone();
        self.pool.clear();
        list
    }
    /// The robot's present job as a candidate, for when it cannot be changed. The observation must be fresh.
    fn current(&mut self, i: usize) -> Candidate {
        let Job { act, id, p } = self.bots[i].job;
        let qty = match act {
            PRE_BALL | PRE_ELEC => if id == 0 { 1. } else { -1. },
            FLOOR_BALL | LOW..=HIGH | THROW => 1.,
            _ => 0.,
        };
        control::add(self, i, act, id, p, qty);
        self.pool.pop().unwrap()
    }
    /// A fixed human or button task with the usual human observation.
    fn posted(&mut self, side: usize, act: usize) -> Candidate {
        control::button_candidates(self, side);
        let mut c = self.pool.pop().unwrap();
        self.pool.clear();
        c.act = act;
        c.qty = match act {
            POUR => self.human[side].elec.div_ceil(50) as f64 / 5.,
            FEED => self.balls.iter().filter(|b| matches!(b.at, At::Human(s, _, _) if s == side)).count() as f64 / 12.,
            BUTTON_WAIT => c.qty,
            _ => 0.,
        };
        c.x[3] = c.qty;
        c
    }
    fn coach_preload(&mut self, i: usize) -> Candidate {
        let side = i / 3;
        let own = self.options(side);
        let mut lists: [Vec<Candidate>; 5] = std::array::from_fn(|_| vec![]);
        for k in 0..3 {
            if side * 3 + k != i {
                lists[k].push(self.current(side * 3 + k))
            }
        }
        lists[3].push(self.posted(side, HUMAN_WAIT));
        lists[4].push(self.posted(side, BUTTON_WAIT));
        lists[i % 3] = own;
        let mut rng = self.tie[side];
        let pick = coach::decide(self, side, &lists, &mut rng);
        self.tie[side] = rng;
        lists[i % 3][pick[i % 3]]
    }
    /// Every actor's options in one snapshot, and which actors may change. A present task comes first.
    fn gather(&mut self, side: usize) -> ([Vec<Candidate>; 5], [bool; 5]) {
        let first = |list: &mut Vec<Candidate>, act: usize, id: usize| {
            let n = list.iter().position(|c| (c.act, c.id) == (act, id));
            if let Some(n) = n {
                list[..=n].rotate_right(1)
            }
            n.is_some()
        };
        let mut lists: [Vec<Candidate>; 5] = std::array::from_fn(|_| vec![]);
        let mut free = [true; 5];
        for k in 0..3 {
            let i = side * 3 + k;
            control::robot_candidates(self, i);
            let mut list = self.options(side);
            let found = first(&mut list, self.bots[i].job.act, self.bots[i].job.id);
            free[k] = !self.down(i) && !self.locked(i);
            if !free[k] {
                if found { list.truncate(1) } else { list = vec![self.current(i)] }
            }
            lists[k] = list
        }
        free[3] = !self.human[side].busy;
        lists[3] = if free[3] {
            control::human_candidates(self, side);
            let mut list = self.options(side);
            first(&mut list, HUMAN_WAIT, 0);
            list
        } else {
            vec![self.posted(side, self.human[side].act)]
        };
        free[4] = self.bonus[side] > 0 && self.active[side] <= self.t && !self.auto();
        lists[4] = if free[4] {
            control::button_candidates(self, side);
            let mut list = self.options(side);
            first(&mut list, BUTTON_WAIT, 0);
            list
        } else {
            vec![self.posted(side, BUTTON_WAIT)]
        };
        (lists, free)
    }
    fn coach_decide(&mut self, side: usize) -> ([Candidate; 5], [bool; 5]) {
        let hidden = self.hide(side, false);
        let (lists, free) = self.gather(side);
        let mut rng = self.tie[side];
        let pick = coach::decide(self, side, &lists, &mut rng);
        self.tie[side] = rng;
        self.show(side, hidden);
        self.coach_steps[side] += 1;
        (std::array::from_fn(|k| lists[k][if free[k] { pick[k] } else { 0 }]), free)
    }
    /// Coached alliances decide before anyone moves. Both plans are complete before either is carried out.
    fn coaches(&mut self) {
        if [AUTO, END].iter().any(|t| self.tick == (t / DT).round() as usize) {
            self.wake = [true; 2]
        }
        let mut plans = [None; 2];
        for side in 0..2 {
            if self.coached(side) && (self.wake[side] || self.tick >= self.due[side]) {
                self.wake[side] = false;
                self.due[side] = self.tick + COACH_TICKS;
                plans[side] = Some(self.coach_decide(side))
            }
        }
        for (side, plan) in plans.into_iter().enumerate() {
            if let Some((c, free)) = plan {
                self.dispatch(side, c, free)
            }
        }
    }
    fn dispatch(&mut self, side: usize, c: [Candidate; 5], free: [bool; 5]) {
        if self.rules.record {
            let text: Vec<String> = (0..5)
                .map(|k| {
                    let who = if k < 3 { format!("R{}", side * 3 + k) } else { ["human", "button"][k - 3].into() };
                    let state = if !free[k] {
                        "fixed"
                    } else if k > 2 {
                        "chosen"
                    } else {
                        let j = self.bots[side * 3 + k].job;
                        if (j.act, j.id) == (c[k].act, c[k].id) {
                            "keeps"
                        } else if j.act == WAIT || j.act < 2 {
                            "starts"
                        } else {
                            "interrupts"
                        }
                    };
                    format!("{who} {state} {} {} ({:.1},{:.1})", NAMES[c[k].act], c[k].id, c[k].p.x, c[k].p.y)
                })
                .collect();
            let n = self.coach_steps[side];
            self.note(|| format!("COACH side {side} #{n}: {}", text.join(" | ")))
        }
        for k in 0..3 {
            if free[k] {
                self.order(side * 3 + k, c[k])
            }
        }
        if free[3] {
            self.serve(side, c[3])
        }
        if free[4] && c[4].act == PRESS {
            self.press(side)
        }
    }
    /// Give a robot its instruction. An unchanged one continues with its progress.
    fn order(&mut self, i: usize, c: Candidate) {
        let side = i / 3;
        let t = self.t;
        let b = &mut self.bots[i];
        b.think = t + 1.;
        if (b.job.act, b.job.id) != (c.act, c.id) {
            b.job = Job { act: c.act, id: c.id, p: c.p };
            b.work = 0.;
            b.flow = 0.;
            b.mark = (b.b.p, t);
            self.stats[side].start[c.act] += 1.;
            self.note(|| format!("R{i} -> {} {} ({:.1},{:.1})", NAMES[c.act], c.id, c.p.x, c.p.y));
        }
    }
    fn finish(&mut self, i: usize) {
        let act = self.bots[i].job.act;
        self.stats[i / 3].done[act] += 1.;
        self.wake[i / 3] = true;
        let t = self.t;
        let b = &mut self.bots[i];
        b.last = act;
        b.job = Job { act: WAIT, id: 9, p: b.b.p };
        b.work = 0.;
        b.flow = 0.;
        b.think = t;
        b.mark = (b.b.p, t);
    }
    pub fn spill(&mut self, p: V, spread: f64) {
        let q = p + v(gauss(&mut self.rng), gauss(&mut self.rng)) * spread;
        let c = cell_of(q);
        self.cells[c] += 1;
        self.blocks[block(c)] += 1;
    }
    pub fn clear_stacks(&mut self, side: usize, by: usize) {
        let to = if self.rules.corral_own { side } else { 1 - side };
        let n = self.stack(side);
        self.stats[side].clears += 1.;
        if by != side {
            self.stats[by].forced_clears += 1.;
        }
        self.stats[side].lost_to_clear += n.iter().sum::<usize>() as f64;
        let t = self.t;
        let mut k = 0.;
        for b in &mut self.balls {
            if matches!(b.at, At::Hoop(s, _) if s == side) {
                b.at = At::Human(to, t + 3. + 0.5 * k, t + 30.);
                k += 1.
            }
        }
        self.drain[side] += self.tank[side];
        self.tank[side] = 0;
        self.wake = [true; 2];
        self.note(|| format!("CLEAR side {side} by {by} stacks {n:?}"));
    }
    /// One electrolyte enters tank `of` (0, 1) or the bonus tank (2).
    pub fn enter(&mut self, by: usize, of: usize) {
        if of == 2 {
            self.sink += 1;
            if self.sink % 100 == 0 && self.earned < 3 {
                self.earned += 1;
                self.bonus[0] += 1;
                self.bonus[1] += 1;
                self.wake = [true; 2];
                self.note(|| format!("BONUS earned by {by}"));
            }
        } else if self.auto() {
            self.stats[of].auto_tank += 0.5;
            self.drain[of] += 1
        } else if self.endgame() {
            self.stats[of].end_tank += 1. / 3.;
            self.drain[of] += 1
        } else {
            self.tank[of] += 1;
            if self.tank[of] >= 100 {
                self.clear_stacks(of, by);
            }
        }
    }
    pub fn dunk(&mut self, i: usize, k: usize) {
        let side = i / 3;
        let Some(n) = self.bots[i].ball else { return };
        let hit = self.bots[i].rng.draw() < self.bots[i].k.hit[k];
        self.bots[i].ball = None;
        let to = if self.rules.corral_own { side } else { 1 - side };
        if !hit {
            let p = w(side, DOCK[k]);
            let a = self.rng.draw() - 0.5;
            let out = w(side, v(0.5, 0.87)) - w(side, V::ZERO);
            self.balls[n] = Ball { at: At::Floor, p, vel: (out + out.perp() * a * 1.6) * -(0.6 + self.rng.draw()) };
            self.note(|| format!("R{i} misses hoop {k}"));
            return;
        }
        let points = self.hoop_points(k);
        let good = self.counts(side, k);
        let t = self.t;
        if good {
            self.stats[side].dunks[k] += 1.;
            if self.auto() {
                self.stats[side].auto_hoop += points
            } else {
                self.stats[side].hoop += points;
                if self.active[side] > t {
                    self.stats[side].bonus += points
                }
            }
        }
        let stays = good && (!self.auto() || self.rules.auto_stays && self.stack(side)[k] < CAP[k]);
        self.balls[n].at = if stays { At::Hoop(side, k) } else { At::Human(to, t + 3., t + 30.) };
        self.note(|| format!("R{i} dunks {k} good {good}"));
    }
    /// Work by a robot in place. Returns true when the job has ended.
    fn act(&mut self, i: usize) -> bool {
        let side = i / 3;
        let t = self.t;
        let Job { act, id, .. } = self.bots[i].job;
        if t < self.bots[i].stall {
            return false;
        }
        let b = &self.bots[i];
        let (pos, form) = (b.b.p, b.form);
        let near = |p: V, d: f64| pos.dist(p) < d && b.b.vel.len() < 0.8;
        match act {
            FLOOR_BALL => {
                let ball = self.balls[id];
                if !matches!(ball.at, At::Floor | At::Flight(_)) || b.ball.is_some() {
                    return true;
                }
                if ball.at == At::Floor && pos.dist(ball.p) < 0.72 {
                    self.bots[i].work += DT;
                    if self.bots[i].work >= self.bots[i].k.pick * form {
                        self.balls[id].at = At::Held(i);
                        self.bots[i].ball = Some(id);
                        return true;
                    }
                } else {
                    self.bots[i].work = 0.
                }
            }
            BOX_BALL => return b.ball.is_some(),
            LOW..=HIGH => {
                let k = act - LOW;
                if b.ball.is_none() || !self.counts(side, k) {
                    return true;
                }
                if near(w(side, DOCK[k]), 0.14) {
                    self.bots[i].work += DT;
                    if self.bots[i].work >= self.bots[i].k.dunk[k] * form {
                        self.dunk(i, k);
                        return true;
                    }
                } else {
                    self.bots[i].work = 0.
                }
            }
            FLOOR_ELEC => {
                let room = b.k.cap as usize - b.elec;
                if room == 0 || self.blocks[id] < 2 {
                    return true;
                }
                let mut reach = [0usize; 16];
                let (mut m, mut total) = (0, 0);
                for c in near_cells(pos, 0.72) {
                    if self.cells[c] > 0 && m < 16 {
                        reach[m] = c;
                        m += 1;
                        total += self.cells[c] as usize
                    }
                }
                if total > 0 {
                    let rate = b.k.intake.min(1. + 1.2 * total as f64) / form;
                    self.bots[i].flow += rate * DT;
                    while self.bots[i].flow >= 1. {
                        self.bots[i].flow -= 1.;
                        let Some(&c) = reach[..m].iter().find(|&&c| self.cells[c] > 0) else { break };
                        if self.bots[i].elec >= self.bots[i].k.cap as usize {
                            break;
                        }
                        self.cells[c] -= 1;
                        self.blocks[block(c)] -= 1;
                        self.bots[i].elec += 1;
                        if poly(w(1 - side, cell_at(c)), &TANK_ZONE) < 0. {
                            self.stats[side].stolen_elec += 1.
                        }
                    }
                }
                let b = &mut self.bots[i];
                if b.elec >= b.k.cap as usize || self.blocks[id] < 2 {
                    if b.rng.draw() < 0.05 {
                        b.stall = t + 2.
                    }
                    return true;
                }
            }
            BOX_ELEC => return b.elec as f64 >= b.k.cap || self.human[side].elec == 0,
            OWN_TANK | BONUS_TANK | ENEMY_TANK | RESERVE => {
                if b.elec == 0 || act == ENEMY_TANK && (self.auto() || self.endgame()) {
                    return true;
                }
                let goal = b.job.p;
                if near(goal, 0.2) {
                    let far = id == 1 && act != BONUS_TANK;
                    let rate = if far { b.k.shot } else { b.k.dump };
                    self.bots[i].work += DT;
                    if self.bots[i].work < 0.35 {
                        return false;
                    }
                    self.bots[i].flow += rate * DT / form;
                    let of = match act {
                        OWN_TANK => side,
                        ENEMY_TANK => 1 - side,
                        _ => 2,
                    };
                    let clears = self.stats[side].clears + self.stats[1 - side].clears;
                    while self.bots[i].flow >= 1. && self.bots[i].elec > 0 {
                        self.bots[i].flow -= 1.;
                        self.bots[i].elec -= 1;
                        if act == RESERVE {
                            self.spill(w(side, DRAIN), if far { 0.9 } else { 0.5 });
                            continue;
                        }
                        let hit = if far { 0.75 } else { 0.95 };
                        if self.bots[i].rng.draw() < hit {
                            self.enter(side, of)
                        } else {
                            let c = if of == 2 { BONUS } else { w(of, TANK) };
                            self.spill(c + (pos - c).unit() * 0.9, 0.5)
                        }
                    }
                    if self.bots[i].elec == 0 || self.stats[side].clears + self.stats[1 - side].clears > clears {
                        return true;
                    }
                }
            }
            THROW => {
                let Some(n) = b.ball else { return true };
                if near(b.job.p, 0.5) {
                    self.bots[i].work += DT;
                    if self.bots[i].work >= 0.8 * form {
                        self.bots[i].ball = None;
                        let p = w(side, FRONT) + v(gauss(&mut self.rng), gauss(&mut self.rng)) * 0.7;
                        let p = tanks().clamp(p, 0.2);
                        self.balls[n] = Ball { at: At::Flight(t + 0.3 + p.dist(pos) / 9.), p, vel: V::ZERO };
                        self.note(|| format!("R{i} throws ball {n}"));
                        return true;
                    }
                }
            }
            SHADOW => {
                if safe(1 - side, self.bots[id].b.p) || t < b.back {
                    return true;
                }
            }
            _ => {}
        }
        false
    }
    /// Where a robot should drive for its current job.
    fn target(&mut self, i: usize) -> V {
        let side = i / 3;
        let Job { act, id, p } = self.bots[i].job;
        let pos = self.bots[i].b.p;
        match act {
            FLOOR_BALL => {
                let q = self.balls[id].p + self.balls[id].vel * 0.3;
                if clear(q, R) && q.dist(pos) > 0.55 { q } else if q.dist(pos) <= 0.55 { pos } else { self.fit(q) }
            }
            FLOOR_ELEC => {
                let mut best = (-1., pos);
                let (bx, by) = (id % 11 * 3, id / 11 * 3);
                for y in by..(by + 3).min(NY) {
                    for x in bx..bx + 3 {
                        let c = y * NX + x;
                        if self.cells[c] > 0 {
                            let q = cell_at(c);
                            let s = self.cells[c] as f64 / (0.4 + q.dist(pos));
                            if s > best.0 {
                                best = (s, q)
                            }
                        }
                    }
                }
                if best.1.dist(pos) < 0.35 { pos } else { self.fit(best.1) }
            }
            LOW..=HIGH => {
                // Wait clear of a partner who is using or leaving this place.
                let dock = w(side, DOCK[act - LOW]);
                let mine = pos.dist(dock);
                let busy = (side * 3..side * 3 + 3).any(|j| {
                    let d = self.bots[j].b.p.dist(dock);
                    j != i && d < 0.95 && d < mine
                });
                self.bots[i].queue = busy;
                if busy { w(side, DOCK[act - LOW] + v(-0.497, -0.868) * 1.75) } else { dock }
            }
            BOX_BALL | BOX_ELEC => {
                let spot = |k: usize| w(side, STATION[k]);
                let taken = |k: usize| (0..6).any(|j| j != i && self.bots[j].b.p.dist(spot(k)) < 0.75 && self.bots[j].b.p.dist(spot(k)) < pos.dist(spot(k)));
                spot(taken(0) as usize)
            }
            OWN_TANK | ENEMY_TANK if id == 0 => self.tank_spot(i, if act == OWN_TANK { side } else { 1 - side }, 1.14),
            OWN_TANK | ENEMY_TANK => self.tank_spot(i, if act == OWN_TANK { side } else { 1 - side }, 3.1),
            BONUS_TANK => {
                let mut best = (1e9, p);
                for &dir in &ring().0 {
                    let q = BONUS + dir * 1.14;
                    let mut d = q.dist(pos);
                    for j in 0..6 {
                        if j != i && self.bots[j].b.p.dist(q) < 1.05 {
                            d += 4.
                        }
                    }
                    if d < best.0 {
                        best = (d, q)
                    }
                }
                best.1
            }
            SHADOW => {
                let o = &self.bots[id];
                let to = if o.ball.is_some() {
                    w(1 - side, DOCK[2])
                } else if o.elec > 20 {
                    w(1 - side, TANK)
                } else {
                    o.b.p + o.b.vel
                };
                let q = o.b.p + o.b.vel * 0.25 + (to - o.b.p).unit() * 0.95;
                if clear(q, R) { q } else { self.fit(q) }
            }
            _ => p,
        }
    }
    fn tank_spot(&self, i: usize, of: usize, r: f64) -> V {
        let pos = self.bots[i].b.p;
        let mut best = (1e9, V::ZERO);
        let mut taken = 0;
        for &dir in &ring().1 {
            let q = w(of, TANK + dir * r);
            let mut d = q.dist(pos);
            for j in 0..6 {
                let o = self.bots[j].b.p.dist(q);
                if j != i && o < 0.95 && o < q.dist(pos) {
                    d += 5.;
                    taken += 1
                }
            }
            if d < best.0 {
                best = (d, q)
            }
        }
        if taken >= 3 { w(of, TANK + v(0.866, -0.5) * (r + 1.3)) } else { best.1 }
    }
    fn fit(&self, p: V) -> V {
        let mut b = Body { p, r: R + 0.01, ..Body::default() };
        for _ in 0..3 {
            contain(&mut b)
        }
        b.p
    }
    fn humans(&mut self, side: usize) {
        let t = self.t;
        if self.human[side].busy && t >= self.human[side].until {
            self.human[side].busy = false;
            let act = self.human[side].act;
            self.stats[side].done[act] += 1.;
            let at = |g: &World, i: usize| g.bots[i].b.p.dist(w(side, BOX)) < 1.25;
            if act == POUR {
                let n = 50.min(self.human[side].elec);
                self.human[side].elec -= n;
                let i = (side * 3..side * 3 + 3)
                    .filter(|&i| at(self, i) && (self.bots[i].elec as f64) < self.bots[i].k.cap)
                    .max_by_key(|&i| self.bots[i].k.cap as usize - self.bots[i].elec);
                let mut take = 0;
                if let Some(i) = i {
                    take = (n * 9 / 10).min(self.bots[i].k.cap as usize - self.bots[i].elec);
                    self.bots[i].elec += take;
                    self.bots[i].think = t
                }
                for _ in take..n {
                    self.spill(w(side, v(4.8, 1.0)), 0.6)
                }
                self.note(|| format!("side {side} pours, robot {i:?} takes {take}"));
            } else if act == FEED {
                let ready = (0..30)
                    .filter_map(|n| match self.balls[n].at {
                        At::Human(s, r, d) if s == side && r <= t => Some((n, d)),
                        _ => None,
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((n, _)) = ready {
                    let i = (side * 3..side * 3 + 3).find(|&i| at(self, i) && self.bots[i].ball.is_none());
                    if let Some(i) = i {
                        self.balls[n].at = At::Held(i);
                        self.bots[i].ball = Some(n);
                        self.bots[i].think = t;
                    } else {
                        let p = w(side, v(4.8 + 0.4 * gauss(&mut self.human[side].rng), 1.1));
                        let out = w(side, v(0.3 * gauss(&mut self.human[side].rng), 1.1)) - w(side, V::ZERO);
                        self.balls[n] = Ball { at: At::Floor, p, vel: out };
                    }
                    self.note(|| format!("side {side} feeds ball {n} to {i:?}"));
                }
            }
            self.human[side].think = t;
            if self.coached(side) {
                self.human[side].act = HUMAN_WAIT;
                self.wake[side] = true
            }
        }
        // G21 foul for each cleared basketball held past its limit.
        for b in &mut self.balls {
            if let At::Human(s, r, d) = b.at {
                if s == side && t > d {
                    self.stats[1 - side].foul += 10.;
                    b.at = At::Human(s, r, 1e9)
                }
            }
        }
        if self.coached(side) {
            return;
        }
        if !self.human[side].busy && t >= self.human[side].think {
            control::human_candidates(self, side);
            let mut rng = self.human[side].rng;
            let c = self.choose(side, None, None, &mut rng);
            self.human[side].rng = rng;
            self.serve(side, c)
        }
        if self.bonus[side] > 0 && self.active[side] <= t && t >= self.button[side] && !self.auto() {
            control::button_candidates(self, side);
            let mut rng = self.human[side].rng;
            let c = self.choose(side, None, None, &mut rng);
            self.human[side].rng = rng;
            self.button[side] = t + 0.5;
            if c.act == PRESS {
                self.press(side)
            }
        }
    }
    fn serve(&mut self, side: usize, c: Candidate) {
        let t = self.t;
        let h = &mut self.human[side];
        h.act = c.act;
        h.think = t + 0.5;
        if c.act != HUMAN_WAIT {
            h.busy = true;
            h.until = t + (if c.act == POUR { self.rules.pour } else { self.rules.feed }) * (0.9 + 0.2 * h.rng.draw());
            self.stats[side].start[c.act] += 1.
        }
    }
    fn press(&mut self, side: usize) {
        self.bonus[side] -= 1;
        self.active[side] = self.t + 10.;
        self.stats[side].bonuses += 1.;
        self.stats[side].start[PRESS] += 1.;
        self.note(|| format!("side {side} presses bonus"));
    }
    pub fn step(&mut self) {
        self.t = self.tick as f64 * DT;
        let t = self.t;
        if self.tick == (END / DT).round() as usize {
            for s in 0..2 {
                self.drain[s] += self.tank[s];
                self.tank[s] = 0;
                self.stats[s].reserve_end = self.reserve(s) as f64;
                self.stats[s].hopper_end = (s * 3..s * 3 + 3).map(|i| self.bots[i].elec as f64).sum();
            }
        }
        self.coaches();
        // A seeded side goes first and the order alternates each step.
        let flip = (self.tick + (self.rng.0 as usize & 1)) % 2 * 3;
        for n in 0..6 {
            let i = (n + flip) % 6;
            if self.down(i) {
                self.bots[i].b.want = V::ZERO;
                continue;
            }
            let coached = self.coached(i / 3);
            if !coached && !self.locked(i) && (t >= self.bots[i].think || self.bots[i].job.act < 2) {
                self.think(i)
            }
            if self.act(i) {
                self.finish(i);
                // A coached robot gets its next instruction with its partners at the next step.
                if !coached {
                    self.think(i)
                }
            }
            self.bots[i].queue = false;
            let goal = self.target(i);
            if self.bots[i].job.act != FLOOR_BALL {
                self.bots[i].job.p = goal
            }
            let b = &mut self.bots[i];
            if self.tick >= b.routed.0 || b.routed.1.dist(goal) > 0.4 {
                graph().route(b.b.p, goal, &mut b.route);
                b.routed = (self.tick + 40, goal)
            } else if b.route.len > 0 {
                let n = b.route.len - 1;
                b.route.points[n] = goal
            }
            let next = b.route.point(graph(), b.b.p);
            let d = next - b.b.p;
            let left = d.len() + b.route.remaining();
            let top = b.k.speed;
            b.b.goal = Some(goal);
            b.b.want = if left < 0.03 || t < b.stall { V::ZERO } else { d.unit() * top.min((1.7 * b.k.accel * left).sqrt()) };
            // Give up a blocked approach for a moment.
            let trying = left > 0.25 && !matches!(b.job.act, WAIT | SHADOW);
            if !trying || b.b.p.dist(b.mark.0) > 0.35 {
                b.mark = (b.b.p, t)
            } else if t - b.mark.1 > 2. {
                b.avoid = (b.job.act, b.job.id, t + 3.);
                b.mark = (b.b.p, t);
                b.think = t;
                self.wake[i / 3] = true
            }
        }
        // Drivers adjust their steering ten times a second.
        let snap: [Body; 6] = std::array::from_fn(|i| self.bots[i].b);
        for i in 0..6 {
            if t >= self.bots[i].dead.0 && t < self.bots[i].dead.1 {
                continue;
            }
            if self.bots[i].work > 0. && !matches!(self.bots[i].job.act, FLOOR_BALL) {
                self.bots[i].steer = V::ZERO;
                continue;
            }
            if self.tick % 2 == 1 {
                self.bots[i].b.want = self.bots[i].steer;
                continue;
            }
            let working = |j: usize| self.bots[j].work > 0. || matches!(self.bots[j].job.act, BOX_BALL | BOX_ELEC) && self.bots[j].b.p.dist(self.bots[j].job.p) < 0.2;
            let drivers: [Driver; 6] = std::array::from_fn(|j| {
                let foe = j / 3 != i / 3;
                let mut b = snap[j];
                if foe {
                    b.goal = None;
                    b.want = b.vel
                }
                Driver {
                    b,
                    guessed: foe,
                    fixed: j != i && !foe && working(j),
                    ignore: snap[j].p.dist(snap[i].p) > 4.5 || self.bots[i].job.act == SHADOW && self.bots[i].job.id == j,
                    priority: if self.bots[j].job.act == WAIT || self.bots[j].queue { 0 } else { 1 },
                }
            });
            self.bots[i].steer = steer_in(i, &drivers, clear, 2. * DT, 0.12);
            self.bots[i].b.want = self.bots[i].steer;
        }
        let before: [V; 6] = std::array::from_fn(|i| self.bots[i].b.p);
        for b in &mut self.bots {
            b.b.advance(DT, false);
            contain(&mut b.b)
        }
        for _ in 0..2 {
            for i in 0..6 {
                for j in i + 1..6 {
                    let (l, r) = self.bots.split_at_mut(j);
                    if tanks().resolve(&mut l[i].b, &mut r[0].b, 0.4).is_some() {
                        contain(&mut l[i].b);
                        contain(&mut r[0].b);
                    }
                }
            }
        }
        self.contacts();
        for i in 0..6 {
            let moved = before[i].dist(self.bots[i].b.p);
            let b = &mut self.bots[i];
            if !b.exited && self.t < AUTO {
                let q = w(i / 3, b.b.p);
                if poly(q, if b.auto_zone == 0 { &DUNK_ZONE[..] } else { &TANK_ZONE[..] }) >= R {
                    b.exited = true;
                    self.stats[i / 3].exit += 6.
                }
            }
            let s = &mut self.stats[i / 3];
            if b.job.act == WAIT {
                s.waiting += DT
            }
            let useful = b.work > 0. || b.job.act == FLOOR_ELEC && b.flow > 0. || matches!(b.job.act, WAIT | SHADOW);
            if moved < 0.01 && !useful {
                self.stop[i] += DT;
                s.stopped += DT;
                s.longest_stop = s.longest_stop.max(self.stop[i])
            } else {
                self.stop[i] = 0.
            }
        }
        for b in &mut self.balls {
            match b.at {
                At::Flight(until) if t >= until => b.at = At::Floor,
                At::Floor if b.vel.sq() > 1e-4 => {
                    let mut body = Body { p: b.p + b.vel * DT, vel: b.vel * (1. - 1.2 * DT), r: 0.12, ..Body::default() };
                    contain(&mut body);
                    b.p = body.p;
                    b.vel = body.vel
                }
                _ => {}
            }
        }
        for s in 0..2 {
            self.flow[s] = (self.flow[s] + self.rules.drain * DT).min(2.);
            while self.flow[s] >= 1. && self.drain[s] > 0 {
                self.flow[s] -= 1.;
                self.drain[s] -= 1;
                self.spill(w(s, DRAIN), 0.6)
            }
            self.humans(s)
        }
        if self.rules.record && self.tick % 10 == 0 {
            let s = self.bots.iter().enumerate().map(|(i, b)| format!("{i}:{:.1},{:.1} {}{}{}", b.b.p.x, b.b.p.y, NAMES[b.job.act], if b.ball.is_some() { "*" } else { "" }, b.elec)).collect::<Vec<_>>().join(" | ");
            self.note(|| format!("@ {s}"))
        }
        self.tick += 1;
        if self.tick == STEPS {
            self.t = LAST;
            for s in 0..2 {
                let n = self.stack(s);
                self.stats[s].stacks = (0..3).filter(|&k| n[k] >= CAP[k]).count() as f64 * 20.
            }
        }
    }
    fn contacts(&mut self) {
        for i in 0..6 {
            let mut held = false;
            for j in 0..6 {
                if i == j {
                    continue;
                }
                let on = self.bots[i].b.p.dist(self.bots[j].b.p) < 2. * R + 0.02;
                if i / 3 == j / 3 {
                    if on {
                        self.stats[i / 3].partner += DT
                    }
                    continue;
                }
                let fresh = on && self.touch[i][j] > 0.5;
                self.touch[i][j] = if on { 0. } else { self.touch[i][j] + DT };
                if on {
                    self.stats[i / 3].contact += DT;
                    held |= self.bots[i].job.act == SHADOW && self.bots[j].b.vel.len() < 1.
                }
                // Robot i touching a protected robot j, or across the line in AUTO.
                let p = w(i / 3, self.bots[i].b.p);
                if fresh {
                    // G02: a foul sought by a shadowing robot is not called.
                    if safe(j / 3, self.bots[j].b.p) && self.bots[j].job.act != SHADOW {
                        self.stats[j / 3].foul += 10.
                    }
                    if self.t < AUTO && p.y < BONUS.y {
                        self.stats[j / 3].foul += 20.
                    }
                }
            }
            self.bots[i].pin = if held { self.bots[i].pin + DT } else { 0. };
            if self.bots[i].pin > 4. {
                self.bots[i].back = self.t + 3.;
                self.bots[i].pin = 0.
            }
        }
    }
    /// Loose electrolytes in the own tank zone.
    pub fn reserve(&self, side: usize) -> usize {
        // Rows 4 and 5, columns 0 and 1 of the blocks for red; mirrored for blue.
        let b = |k: usize| self.blocks[if side == 0 { k } else { BLOCKS - 1 - k }];
        b(4 * 11) + b(4 * 11 + 1) + b(5 * 11) + b(5 * 11 + 1) + self.drain[side]
    }
    pub fn count(&self) -> usize {
        self.cells.iter().map(|&n| n as usize).sum::<usize>()
            + self.bots.iter().map(|b| b.elec).sum::<usize>()
            + self.human.iter().map(|h| h.elec).sum::<usize>()
            + self.tank.iter().sum::<usize>()
            + self.drain.iter().sum::<usize>()
            + self.sink
    }
    pub fn run(mut self) -> Self {
        while self.tick < STEPS {
            self.step()
        }
        self
    }
}
pub fn near_cells(p: V, r: f64) -> impl Iterator<Item = usize> {
    let (sx, sy) = (NX as f64 / SIZE.x, NY as f64 / SIZE.y);
    let lo = |a: f64, s: f64| ((a - r) * s).max(0.) as usize;
    let hi = |a: f64, s: f64, n: usize| (((a + r) * s) as usize).min(n - 1);
    let (x0, x1, y0, y1) = (lo(p.x, sx), hi(p.x, sx, NX), lo(p.y, sy), hi(p.y, sy, NY));
    (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| y * NX + x)).filter(move |&c| cell_at(c).dist(p) < r)
}
#[cfg(test)]
mod coach_tests {
    use super::*;
    fn game(seed: u32) -> World<'static> {
        World::new(roster(seed), [Brain::PublicManual, Brain::PublicManual], seed, Rules::default())
    }
    #[test]
    fn coached_matches_conserve_and_repeat() {
        let joint = Policy::new(2 * A, coach::WIDTH);
        let single = Policy::new(A, coach::WIDTH);
        for seed in 0..2 {
            let mut last = None;
            for record in [false, true] {
                let brain = if seed == 0 {
                    [Brain::Coach(&joint, true), Brain::PublicManual]
                } else {
                    [Brain::Manual, Brain::Coach(&single, false)]
                };
                let mut g = World::new(roster(seed), brain, seed, Rules { record, ..Rules::default() });
                while g.tick < STEPS {
                    g.step();
                    assert_eq!(g.count(), 500);
                    assert!(g.t < 75.05 || g.human.iter().all(|h| h.elec == 0));
                    for (i, b) in g.bots.iter().enumerate() {
                        assert_eq!(g.balls.iter().filter(|x| x.at == At::Held(i)).count(), b.ball.is_some() as usize)
                    }
                }
                for s in 0..2 {
                    assert_eq!(g.coach_steps[s] >= STEPS / COACH_TICKS, g.coached(s))
                }
                assert_eq!(record, g.log.iter().any(|l| l.contains("COACH")));
                let result = (g.score(), g.sink, g.coach_steps);
                if let Some(l) = last {
                    assert_eq!(l, result, "recording changed the match")
                }
                last = Some(result)
            }
        }
    }
    #[test]
    fn opponent_intent_is_hidden_and_restored() {
        for side in 0..2 {
            let mut g = game(3);
            for _ in 0..500 {
                g.step()
            }
            let o = (1 - side) * 3;
            g.bots[o].job = Job { act: SHADOW, id: side * 3, p: V::ZERO };
            g.bots[o].b.goal = Some(V::ZERO);
            g.human[1 - side].busy = true;
            g.bots[o].elec = 7;
            let (p, start) = (g.bots[o].b.p, g.stats[1 - side].start.clone());
            let h = g.hide(side, false);
            assert_eq!((g.bots[o].job.act, g.bots[o].b.goal.is_none(), g.human[1 - side].busy), (WAIT, true, false));
            assert_eq!((g.bots[o].b.p.dist(p), g.bots[o].elec), (0., 0), "only the position stays visible");
            g.show(side, h);
            assert_eq!(g.bots[o].elec, 7);
            assert_eq!((g.bots[o].job.act, g.bots[o].b.goal.is_some(), g.human[1 - side].busy), (SHADOW, true, true));
            assert_eq!(g.stats[1 - side].start, start)
        }
    }
    #[test]
    fn present_task_is_first_and_fixed_actors_have_one_option() {
        for side in 0..2 {
            let mut g = game(5);
            g.t = 50.;
            let i = side * 3;
            g.bots[i].dead = (1e9, 1e9);
            g.bots[i].job = Job { act: WAIT, id: 2, p: w(side, WAITS[2]) };
            g.bots[i + 1].job = Job { act: HIGH, id: 0, p: w(side, DOCK[2]) };
            g.bots[i + 1].work = 0.5;
            g.bots[i + 2].stop_for_test();
            g.human[side].busy = true;
            g.human[side].act = POUR;
            let (lists, free) = g.gather(side);
            assert_eq!(free, [true, false, false, false, false]);
            assert_eq!((lists[0][0].act, lists[0][0].id), (WAIT, 2));
            assert!(lists[0].len() > 1 && lists[1..].iter().all(|l| l.len() == 1));
            assert_eq!([lists[1][0].act, lists[3][0].act, lists[4][0].act], [HIGH, POUR, BUTTON_WAIT]);
            assert!(g.pool.is_empty())
        }
    }
}
