//! Search over programs by official match margin (PROTOCOL.md). One run is one arm and one seed. Results do not depend on the
//! number of threads: candidates are drawn in batches from one stream and merged in order.
use crate::{ROSTER, control::*, draft, field::*, world::{program::*, *}};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::{Random, V, v};
use std::{fs, io::Write, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Arm { Hybrid, Fixed }
impl Arm {
    pub fn read(s: &str) -> Self {
        match s { "H" => Arm::Hybrid, "F" => Arm::Fixed, _ => panic!("arm is H or F") }
    }
}
pub const WIDTH: usize = 3 * MEASURES;
pub type Behaviour = [f64; WIDTH];
/// Full scale of each measure. Fixed in advance, the same for both arms. More than 1.25 times it counts as that, so that no single
/// runaway count decides what is different.
const SCALE: [f64; MEASURES] = [1., 1., 1., 12., 12., 12., 8., 10., 10., 40., 25., 5., 1., 1.];

// ---- Drawing programs --------------------------------------------------------------------------------------------------

fn uni(r: &mut Random, a: f64, b: f64) -> f64 { a + (b - a) * r.draw() }
fn coin(r: &mut Random, p: f64) -> bool { r.draw() < p }
fn anywhere(r: &mut Random) -> V { v(uni(r, 0., L), uni(r, 0., W)) }
fn shift(r: &mut Random) -> V {
    let (d, a) = (uni(r, 0., 3.), uni(r, 0., std::f64::consts::TAU));
    v(d * sim_core::libm::cos(a), d * sim_core::libm::sin(a))
}
fn foe(r: &mut Random) -> Foe {
    match r.index(5) { 0 => Foe::Near, 1 => Foe::NearShared(r.index(SHARED)), 2 => Foe::Armed, 3 => Foe::Empty, _ => Foe::Slot(r.index(3)) }
}
fn anchor(r: &mut Random) -> Anchor {
    match r.index(7) {
        0 => Anchor::Fixed(anywhere(r)), 1 => Anchor::Shared(r.index(SHARED)), 2 => Anchor::Me, 3 => Anchor::Mate(1 + r.index(2)),
        4 => Anchor::Foe(foe(r)), 5 => Anchor::Note, _ => Anchor::Aim,
    }
}
fn place(arm: Arm, r: &mut Random) -> Place {
    if arm == Arm::Fixed { return Place::Known(r.index(KNOWN)) }
    match r.index(4) {
        0 => Place::At(anywhere(r)), 1 => Place::Shared(r.index(SHARED)), 2 => Place::By(anchor(r), shift(r)),
        _ => Place::Between(anchor(r), anchor(r), r.draw()),
    }
}
fn chain(r: &mut Random) -> Chain {
    match r.index(3) { 0 => Chain::Number(r.index(3)), 1 => Chain::Nearest, _ => Chain::Mate }
}
/// Every command of the arm with the same chance.
fn command(arm: Arm, r: &mut Random) -> Cmd {
    let k = r.index(15);
    match k {
        0 => Cmd::Floor { share: coin(r, 0.5) },
        1 => Cmd::Source,
        2 => Cmd::Collect { share: coin(r, 0.5) },
        3 => Cmd::Speaker { min: uni(r, 0.3, 0.95) },
        4 => Cmd::Amp,
        5 => Cmd::Climb(chain(r)),
        6 => Cmd::Trap(chain(r)),
        7 => Cmd::Park,
        8 => Cmd::Defend(foe(r)),
        _ if arm == Arm::Hybrid => match k {
            9 => Cmd::Go(place(arm, r)),
            10 => Cmd::Stay(place(arm, r)),
            11 => Cmd::Take { at: place(arm, r), r: uni(r, 0.5, 6.) },
            12 => Cmd::Release { to: place(arm, r), legal: coin(r, 0.5) },
            13 => Cmd::ShootHere,
            _ => Cmd::Contest(foe(r)),
        },
        9 => Cmd::Near(r.index(NEAR.len())),
        10 => Cmd::Far(r.index(FAR.len())),
        11 => Cmd::PassTo(r.index(LANDINGS.len())),
        12 => Cmd::Meet(r.index(LANDINGS.len())),
        13 => Cmd::WaitAt(r.index(WAITS.len())),
        _ => Cmd::Block(r.index(BLOCKS.len())),
    }
}
fn cond(arm: Arm, r: &mut Random) -> Cond {
    let test = match r.index(9) {
        0 => Test::TimeLeft(uni(r, 3., 150.)),
        1 => Test::Holding,
        2 => Test::MateHolds,
        3 => Test::FoeHolds,
        4 => Test::Lead(uni(r, -20., 20.)),
        5 => Test::Bank(1 + r.index(2) as u32),
        6 => Test::Amplified,
        7 => Test::Within { what: [What::Note, What::Mate, What::Foe][r.index(3)], of: place(arm, r), r: uni(r, 0.5, 5.) },
        _ => Test::Since(uni(r, 0.5, 20.)),
    };
    Cond { not: coin(r, 0.5), test }
}
fn limit(r: &mut Random) -> f64 { sim_core::libm::exp(uni(r, 0., sim_core::libm::log(60.))) }
fn step(arm: Arm, r: &mut Random) -> Step {
    Step { cmd: command(arm, r), only_if: coin(r, 0.3).then(|| cond(arm, r)), until: coin(r, 0.3).then(|| cond(arm, r)), limit: limit(r) }
}
fn block(arm: Arm, first: bool, r: &mut Random) -> Block {
    let n = 1 + r.index(STEPS_MAX);
    Block { from: (!first).then(|| cond(arm, r)), steps: (0..n).map(|_| step(arm, r)).collect() }
}
fn key(r: &mut Random) -> Key { [Key::Slot, Key::Speed, Key::Range, Key::Amp, Key::Climb][r.index(5)] }
fn program(arm: Arm, r: &mut Random) -> Program {
    let n = 1 + r.index(BLOCKS_MAX);
    Program { start: r.index(4), key: key(r), blocks: (0..n).map(|k| block(arm, k == 0, r)).collect() }
}
fn amplify(r: &mut Random) -> Option<Amplify> {
    coin(r, 0.8).then(|| Amplify { armed: r.index(4), within: uni(r, 1., 12.), wait: uni(r, 0., 60.) })
}
fn high(r: &mut Random) -> Option<High> {
    coin(r, 0.8).then(|| High { from: uni(r, 2., 20.), chain: if coin(r, 0.5) { None } else { Some(r.index(3)) } })
}
fn feed(arm: Arm, r: &mut Random) -> Option<Feed> {
    ((arm == Arm::Hybrid || physics().ground >= 0.) && coin(r, 0.5)).then(|| Feed { keep: 1 + r.index(4), until: uni(r, 0., 135.) })
}
pub fn random(arm: Arm, r: &mut Random) -> Alliance {
    Alliance { robots: std::array::from_fn(|_| program(arm, r)), shared: std::array::from_fn(|_| anywhere(r)),
        amplify: amplify(r), high: high(r), feed: feed(arm, r) }
}

impl Alliance {
    /// The same plan with every step that the arm does not have replaced by a random one of the arm.
    pub fn within(&self, arm: Arm, r: &mut Random) -> Self {
        let mut a = self.clone();
        if arm == Arm::Hybrid { return a }
        let known = |p: &Place| matches!(p, Place::Known(_));
        let mut cond = |c: &mut Option<Cond>| if let Some(Cond { test: Test::Within { of, .. }, .. }) = c && !known(of) { *of = Place::Known(r.index(KNOWN)) };
        for b in a.robots.iter_mut().flat_map(|p| &mut p.blocks) {
            cond(&mut b.from);
            for s in &mut b.steps { cond(&mut s.only_if); cond(&mut s.until) }
        }
        for s in a.robots.iter_mut().flat_map(|p| &mut p.blocks).flat_map(|b| &mut b.steps) {
            if matches!(s.cmd, Cmd::Go(_) | Cmd::Stay(_) | Cmd::Take { .. } | Cmd::Release { .. } | Cmd::ShootHere | Cmd::Contest(_)) { s.cmd = command(arm, r) }
        }
        a
    }
}

// ---- Changing programs -------------------------------------------------------------------------------------------------

fn near(r: &mut Random, x: f64, size: f64, a: f64, b: f64) -> f64 {
    let g = (r.draw() + r.draw() + r.draw() - 1.5) * 2.;
    (x + g * size).clamp(a, b)
}
fn nudge_at(r: &mut Random, p: V) -> V {
    let size = if coin(r, 0.5) { 0.4 } else { 1.5 };
    v(near(r, p.x, size, 0., L), near(r, p.y, size, 0., W))
}
fn nudge_anchor(r: &mut Random, a: Anchor) -> Anchor {
    match a { Anchor::Fixed(p) => Anchor::Fixed(nudge_at(r, p)), _ => anchor(r) }
}
fn nudge_place(arm: Arm, r: &mut Random, p: Place) -> Place {
    if coin(r, 0.25) { return place(arm, r) }
    match p {
        Place::At(p) => Place::At(nudge_at(r, p)),
        Place::By(a, d) => Place::By(a, v(near(r, d.x, 0.6, -3., 3.), near(r, d.y, 0.6, -3., 3.))),
        Place::Between(a, b, f) => match r.index(3) {
            0 => Place::Between(nudge_anchor(r, a), b, f), 1 => Place::Between(a, nudge_anchor(r, b), f),
            _ => Place::Between(a, b, near(r, f, 0.15, 0., 1.)),
        },
        Place::Shared(_) | Place::Known(_) => place(arm, r),
    }
}
fn nudge_cmd(arm: Arm, r: &mut Random, c: Cmd) -> Cmd {
    match c {
        Cmd::Floor { share } => Cmd::Floor { share: !share },
        Cmd::Collect { share } => Cmd::Collect { share: !share },
        Cmd::Speaker { min } => Cmd::Speaker { min: near(r, min, 0.1, 0.05, 0.95) },
        Cmd::Climb(_) => Cmd::Climb(chain(r)),
        Cmd::Trap(_) => Cmd::Trap(chain(r)),
        Cmd::Go(p) => Cmd::Go(nudge_place(arm, r, p)),
        Cmd::Stay(p) => Cmd::Stay(nudge_place(arm, r, p)),
        Cmd::Take { at, r: x } => if coin(r, 0.5) { Cmd::Take { at: nudge_place(arm, r, at), r: x } } else { Cmd::Take { at, r: near(r, x, 0.8, 0.5, 16.) } },
        Cmd::Release { to, legal } => if coin(r, 0.2) { Cmd::Release { to, legal: !legal } } else { Cmd::Release { to: nudge_place(arm, r, to), legal } },
        Cmd::Contest(_) => Cmd::Contest(foe(r)),
        Cmd::Near(_) => Cmd::Near(r.index(NEAR.len())),
        Cmd::Far(_) => Cmd::Far(r.index(FAR.len())),
        Cmd::PassTo(_) => Cmd::PassTo(r.index(LANDINGS.len())),
        Cmd::Meet(_) => Cmd::Meet(r.index(LANDINGS.len())),
        Cmd::WaitAt(_) => Cmd::WaitAt(r.index(WAITS.len())),
        Cmd::Block(_) => Cmd::Block(r.index(BLOCKS.len())),
        Cmd::Defend(_) => Cmd::Defend(foe(r)),
        Cmd::Source | Cmd::Amp | Cmd::Park | Cmd::ShootHere => command(arm, r),
    }
}
fn nudge_cond(arm: Arm, r: &mut Random, c: Cond) -> Cond {
    if coin(r, 0.15) { return cond(arm, r) }
    if coin(r, 0.1) { return Cond { not: !c.not, ..c } }
    let test = match c.test {
        Test::TimeLeft(s) => { let size = if coin(r, 0.5) { 2. } else { 15. }; Test::TimeLeft(near(r, s, size, 1., 150.)) }
        Test::Lead(x) => Test::Lead(near(r, x, 5., -60., 60.)),
        Test::Since(s) => Test::Since(near(r, s, 3., 0.1, 60.)),
        Test::Bank(n) => Test::Bank(3 - n),
        Test::Within { what, of, r: x } => if coin(r, 0.5) { Test::Within { what, of: nudge_place(arm, r, of), r: x } } else { Test::Within { what, of, r: near(r, x, 0.8, 0.3, 10.) } },
        _ => return cond(arm, r),
    };
    Cond { test, ..c }
}
/// One change to one robot's program.
fn change(arm: Arm, r: &mut Random, p: &mut Program, donor: &Program) {
    let b = r.index(p.blocks.len());
    let n = p.blocks[b].steps.len();
    let k = r.index(n);
    match r.index(16) {
        0 | 1 if n < STEPS_MAX => { let s = step(arm, r); p.blocks[b].steps.insert(r.index(n + 1), s) }
        2 if n > 1 => { p.blocks[b].steps.remove(k); }
        3 => p.blocks[b].steps[k] = step(arm, r),
        4 => p.blocks[b].steps[k].cmd = command(arm, r),
        5..=7 => p.blocks[b].steps[k].cmd = nudge_cmd(arm, r, p.blocks[b].steps[k].cmd),
        8 => p.blocks[b].steps[k].limit = limit(r),
        9 => {
            let s = &mut p.blocks[b].steps[k];
            let c = if coin(r, 0.5) { &mut s.only_if } else { &mut s.until };
            *c = match *c { Some(_) if coin(r, 0.4) => None, Some(x) => Some(nudge_cond(arm, r, x)), None => Some(cond(arm, r)) }
        }
        10 if b > 0 => p.blocks[b].from = Some(nudge_cond(arm, r, p.blocks[b].from.unwrap())),
        11 if p.blocks.len() < BLOCKS_MAX => {
            let mut x = if coin(r, 0.5) { block(arm, false, r) } else { donor.blocks[r.index(donor.blocks.len())].clone() };
            if x.from.is_none() { x.from = Some(cond(arm, r)) }
            p.blocks.insert(1 + r.index(p.blocks.len()), x)
        }
        12 if b > 0 => { p.blocks.remove(b); }
        13 => p.start = r.index(4),
        14 => p.key = key(r),
        15 => {
            let x = &donor.blocks[r.index(donor.blocks.len())].steps;
            p.blocks[b].steps[k] = x[r.index(x.len())]
        }
        _ => { let j = r.index(n); p.blocks[b].steps.swap(k, j) }
    }
}
/// How many robots may change at once in one draw, as chances for one, two and three.
pub const TOGETHER: [f64; 3] = [0.5, 0.3, 0.2];
fn mutate(arm: Arm, r: &mut Random, a: &Alliance, donor: &Alliance, single: bool) -> (Alliance, String) {
    let mut a = a.clone();
    let u = r.draw();
    let count = if single || u < TOGETHER[0] { 1 } else if u < TOGETHER[0] + TOGETHER[1] { 2 } else { 3 };
    let mut who = [0, 1, 2];
    for i in (1..3).rev() { who.swap(i, r.index(i + 1)) }
    let mut name = format!("robots {count}");
    for &k in &who[..count] {
        // Programs and parts also spread within an alliance.
        let from = if coin(r, 0.3) { a.robots[r.index(3)].clone() } else { donor.robots[r.index(3)].clone() };
        let from = &from;
        match r.index(12) {
            0 | 2 => { a.robots[k] = from.clone(); name += " copy" }
            1 => { a.robots[k] = program(arm, r); name += " fresh" }
            _ => {
                let mut n = 1;
                while n < 6 && coin(r, 0.45) { n += 1 }
                for _ in 0..n { change(arm, r, &mut a.robots[k], from) }
                name += &format!(" {n}")
            }
        }
    }
    if arm == Arm::Hybrid && coin(r, 0.2) { let k = r.index(SHARED); a.shared[k] = if coin(r, 0.3) { anywhere(r) } else { nudge_at(r, a.shared[k]) }; name += " shared" }
    if coin(r, 0.08) { a.amplify = amplify(r); name += " amplify" }
    if coin(r, 0.04) { a.high = high(r); name += " high" }
    if coin(r, 0.04) { a.feed = feed(arm, r); name += " feed" }
    (a, name)
}

// ---- Playing -----------------------------------------------------------------------------------------------------------

/// What a run is scored on. `Meet` is the planted test task: 1 point per second with a robot standing still in each of two
/// hidden circles, minus one per second with a robot standing in only one of them. Nothing else counts there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Goal { Match, Meet { a: V, b: V, r: f64 } }
impl Goal {
    pub fn planted(seed: u32) -> Self {
        let mut r = Random(seed ^ 0x7a31_55c1);
        loop {
            let (a, b) = (anywhere(&mut r), anywhere(&mut r));
            let f = &maps()[1].field;
            if a.dist(b) > 6. && f.clear(a, R) && f.clear(b, R) { return Goal::Meet { a, b, r: 2.5 } }
        }
    }
}
fn control(a: &Alliance) -> Control { Control::Program(Box::new(a.clone())) }
pub fn run_game<'a>(red: &'a Control, blue: &'a Control, seed: u32, trace: bool) -> World<'a> {
    let d = draft(seed);
    let mut w = World::new(d.map(|k| &ROSTER[k]), [red, blue], seed, trace);
    w.quiet = true;
    w.play();
    w
}
/// Margin of the first side over both seats of one fixture, and what its roles did.
pub fn duel(goal: Goal, a: &Control, b: &Control, seed: u32) -> (f64, Behaviour) {
    let mut m = 0.;
    let mut x = [0.; WIDTH];
    for side in 0..2 {
        let c = if side == 0 { [a, b] } else { [b, a] };
        let w = match goal {
            Goal::Match => {
                let w = run_game(c[0], c[1], seed, false);
                let s = w.score();
                m += (s[side] - s[1 - side]) / 2.;
                w
            }
            Goal::Meet { a, b, r } => {
                let d = draft(seed);
                let mut w = World::new(d.map(|k| &ROSTER[k]), c, seed, false);
                w.quiet = true;
                while w.tick < TICKS {
                    w.step();
                    if w.tick % 5 == 0 {
                        let on = |p: V| w.bots[side * 3..side * 3 + 3].iter().any(|k| k.b.p.dist(own(side, p)) < r && k.b.vel.len() < 0.3);
                        m += match (on(a), on(b)) { (true, true) => 1., (false, false) => 0., _ => -1. } * 5. * DT / 2.;
                    }
                }
                w
            }
        };
        let crew = if matches!(c[side], Control::Program(_)) { w.crew(side) } else { [side * 3, side * 3 + 1, side * 3 + 2] };
        for (role, i) in crew.into_iter().enumerate() {
            for k in 0..MEASURES { x[role * MEASURES + k] += w.stats.behaviour[i][k] / 2. }
        }
    }
    (m, x)
}
const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
/// Distance of two behaviours, whichever robot does which part.
pub fn apart(a: &Behaviour, b: &Behaviour) -> f64 {
    let mut d = [[0.; 3]; 3];
    for (i, row) in d.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            for k in 0..MEASURES { let f = |x: f64| (x / SCALE[k]).min(1.25); *x += (f(a[i * MEASURES + k]) - f(b[j * MEASURES + k])).powi(2) }
        }
    }
    ORDERS.iter().map(|o| d[0][o[0]] + d[1][o[1]] + d[2][o[2]]).fold(f64::INFINITY, f64::min).sqrt()
}

// ---- The archive and the run -------------------------------------------------------------------------------------------

#[derive(Clone, Serialize, Deserialize)]
pub struct Elite {
    pub id: u32,
    pub plan: Alliance,
    /// Margins on the first fixtures of the present epoch, and mean behaviour there.
    pub m: Vec<f64>,
    #[serde(with = "wide")]
    pub x: Behaviour,
    pub parents: Vec<u32>,
    pub op: String,
    pub epoch: usize,
}
mod wide {
    use super::*;
    pub fn serialize<S: serde::Serializer>(x: &Behaviour, s: S) -> Result<S::Ok, S::Error> { x.to_vec().serialize(s) }
    pub fn deserialize<'d, D: serde::Deserializer<'d>>(d: D) -> Result<Behaviour, D::Error> {
        Vec::<f64>::deserialize(d)?.try_into().map_err(|_| serde::de::Error::custom("behaviour width"))
    }
}
impl Elite {
    fn mean(&self, n: usize) -> f64 { let n = n.min(self.m.len()); self.m[..n].iter().sum::<f64>() / n as f64 }
    /// Mean margin with a deduction for few matches.
    fn safe(&self) -> f64 { self.mean(usize::MAX) - 10. / (self.m.len() as f64).sqrt() }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub arm: Arm,
    pub seed: u32,
    pub first_fixture: u32,
    pub goal: Goal,
    pub games: u64,
    pub epochs: usize,
    pub start: usize,
    pub cells: usize,
    pub single: bool,
    pub physics: Physics,
    /// Start from variants of these plans instead of random ones, for refits after the main run.
    #[serde(default)]
    pub from: Vec<Alliance>,
    /// Two of the eight opponents always come from these, if any.
    #[serde(default)]
    pub rivals: Vec<Alliance>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Run { set: Settings, rng: u32, next: u32, played: u64, epoch: usize, hall: Vec<Alliance>, archive: Vec<Elite>, curve: Vec<serde_json::Value>, reach: f64 }

const PANEL: usize = 8;
const LADDER: [usize; 3] = [4, 16, 32];
const BATCH: usize = 96;
/// Plans at the top that always have the full ladder, and the number of finalists.
const FINAL: usize = 12;
/// Fixtures of the reference curve. The reference never plays in the search.
const MONITOR: u32 = 653000;

struct Epoch { goal: Goal, first: u32, panel: Vec<Control> }
impl Epoch {
    /// Plays fixtures `from..to` of the epoch.
    fn play(&self, a: &Alliance, from: usize, to: usize) -> (Vec<f64>, Behaviour) {
        let c = control(a);
        let mut x = [0.; WIDTH];
        let m = (from..to).map(|n| {
            let (m, y) = duel(self.goal, &c, &self.panel[n % self.panel.len()], self.first + n as u32);
            for (x, y) in x.iter_mut().zip(y) { *x += y }
            m
        }).collect();
        (m, x.map(|x| x / (to - from) as f64))
    }
    fn extend(&self, e: &mut Elite, to: usize) -> u64 {
        let n = e.m.len();
        if n >= to { return 0 }
        let (m, x) = self.play(&e.plan, n, to);
        e.m.extend(m);
        for (a, b) in e.x.iter_mut().zip(x) { *a = (*a * n as f64 + b * (to - n) as f64) / to as f64 }
        2 * (to - n) as u64
    }
}
fn ranked(a: &[Elite]) -> Vec<usize> {
    let mut o: Vec<usize> = (0..a.len()).collect();
    o.sort_by(|&i, &j| a[j].safe().total_cmp(&a[i].safe()).then(a[i].id.cmp(&a[j].id)));
    o
}
/// Ranks until the first `n` all have the full ladder behind them, so that nobody leads on a few lucky matches.
fn settle(a: &mut [Elite], e: &Epoch, n: usize) -> u64 {
    let mut games = 0;
    loop {
        let o = ranked(a);
        let need: Vec<bool> = { let mut v = vec![false; a.len()]; o.iter().take(n).for_each(|&k| v[k] = a[k].m.len() < LADDER[2]); v };
        if !need.contains(&true) { return games }
        games += a.par_iter_mut().zip(need).map(|(a, on)| if on { e.extend(a, LADDER[2]) } else { 0 }).sum::<u64>();
    }
}
/// Keeps the archive at its size: of the two most alike plans the weaker one goes, judged on the same fixtures, and on all of them
/// unless it is clearly behind earlier.
fn trim(a: &mut Vec<Elite>, cells: usize, reach: &mut f64, e: Option<&Epoch>) -> u64 {
    let mut games = 0;
    while a.len() > cells {
        let (d, i, j) = (0..a.len()).into_par_iter().map(|i| {
            let mut best = (f64::INFINITY, i, i);
            for j in i + 1..a.len() { let d = apart(&a[i].x, &a[j].x); if d < best.0 { best = (d, i, j) } }
            best
        }).min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1))).unwrap();
        *reach = reach.max(d);
        if let Some(e) = e {
            for (to, slack) in [(LADDER[1], 8.), (LADDER[2], 3.)] {
                let n = a[i].m.len().min(a[j].m.len());
                if n >= to || (a[i].mean(n) - a[j].mean(n)).abs() > slack { continue }
                for k in [i, j] { games += e.extend(&mut a[k], to) }
            }
        }
        let n = a[i].m.len().min(a[j].m.len());
        let out = if a[i].mean(n) < a[j].mean(n) { i } else { j };
        a.swap_remove(out);
    }
    games
}
fn save(path: &Path, text: String) {
    let t = path.with_extension("tmp");
    fs::write(&t, text).unwrap();
    fs::rename(&t, path).unwrap()
}
/// Runs or resumes a search in `dir`. `state.json` is the last finished epoch, `log.jsonl` every plan that entered the archive.
pub fn search(dir: &str, set: Settings) {
    let dir = Path::new(dir);
    fs::create_dir_all(dir).unwrap();
    let state = dir.join("state.json");
    let mut run: Run = if state.exists() {
        let r: Run = serde_json::from_str(&fs::read_to_string(&state).unwrap()).unwrap();
        assert!(serde_json::to_value(&r.set).unwrap() == serde_json::to_value(&set).unwrap(), "{} was started with other settings", dir.display());
        r
    } else {
        Run { rng: set.seed.wrapping_mul(0x9e37_79b1) ^ 0x1234_5678, set, next: 0, played: 0, epoch: 0, hall: vec![], archive: vec![], curve: vec![], reach: 0. }
    };
    let set = run.set.clone();
    // Logs of an unfinished epoch are written again.
    let log = dir.join("log.jsonl");
    if let Ok(t) = fs::read_to_string(&log) {
        let keep: String = t.lines().filter(|l| serde_json::from_str::<serde_json::Value>(l).is_ok_and(|v| (v["epoch"].as_u64().unwrap() as usize) < run.epoch)).map(|l| format!("{l}\n")).collect();
        fs::write(&log, keep).unwrap()
    }
    let clock = std::time::Instant::now();
    // Two fixed references, for the curve only.
    let reference = [Control::Manual(Style::Cycle), crate::tools::load("loops").unwrap()];
    while run.epoch < set.epochs {
        let mut r = Random(run.rng);
        let mut lines = String::new();
        let first = set.first_fixture + run.epoch as u32 * LADDER[2] as u32;
        let e = if run.epoch == 0 {
            // No archive yet: the opponents of the first epoch are random alliances too.
            Epoch { goal: set.goal, first, panel: (0..PANEL).map(|_| control(&random(set.arm, &mut r))).collect() }
        } else {
            let o = ranked(&run.archive);
            let half = o.len().div_ceil(2);
            let get = |k: usize| run.archive[o[k.min(o.len() - 1)]].plan.clone();
            let mut pick = vec![get(0), get(1), get(r.index(half)), run.hall[r.index(run.hall.len())].clone(),
                get(2), get(3), get(r.index(half)), run.hall[r.index(run.hall.len())].clone()];
            Epoch { goal: set.goal, first, panel: { for (k, slot) in [2, 6].into_iter().enumerate() { if !set.rivals.is_empty() { pick[slot] = set.rivals[(run.epoch * 2 + k) % set.rivals.len()].clone() } } pick.drain(..).map(|a| control(&a)).collect() } }
        };
        if run.epoch == 0 {
            let plans: Vec<Alliance> = if set.from.is_empty() { (0..set.start).map(|_| random(set.arm, &mut r)).collect() } else {
                let n = set.from.len();
                (0..set.start).map(|k| {
                    let base = set.from[k % n].within(set.arm, &mut r);
                    let donor = set.from[r.index(n)].within(set.arm, &mut r);
                    if k < n { base } else { mutate(set.arm, &mut r, &base, &donor, false).0 }
                }).collect()
            };
            save(&dir.join("start.json"), serde_json::to_string(&plans).unwrap());
            let played: Vec<_> = plans.par_iter().map(|p| e.play(p, 0, LADDER[0])).collect();
            run.played += 2 * (LADDER[0] * plans.len()) as u64;
            let rows: Vec<_> = played.iter().map(|(m, x)| serde_json::json!([m, x.to_vec()])).collect();
            save(&dir.join("start-played.json"), serde_json::to_string(&rows).unwrap());
            for (plan, (m, x)) in plans.into_iter().zip(played) {
                run.archive.push(Elite { id: run.next, plan, m, x, parents: vec![], op: "start".into(), epoch: 0 });
                run.next += 1;
            }
            // The planted task must not be solved by a lucky start.
            if set.goal != Goal::Match { run.archive.retain(|e| e.mean(LADDER[0]) <= 0.) }
            trim(&mut run.archive, set.cells, &mut run.reach, None);
        } else {
            // Old results do not linger: everything is played again against the new panel.
            for (n, to) in LADDER.into_iter().enumerate() {
                let o = if n == 0 { (0..run.archive.len()).collect() } else { ranked(&run.archive) };
                let take = [usize::MAX, 40, 16][n];
                let mut on = vec![false; run.archive.len()];
                o.iter().take(take).for_each(|&k| on[k] = true);
                run.played += run.archive.par_iter_mut().zip(on).map(|(a, on)| {
                    if !on { return 0 }
                    if n == 0 { a.m.clear() }
                    e.extend(a, to)
                }).sum::<u64>();
            }
            run.played += settle(&mut run.archive, &e, FINAL);
            // The weakest third makes room, or a few cells would hold all the play and the rest stay idle for ever.
            let keep: std::collections::BTreeSet<u32> = ranked(&run.archive).into_iter().take((set.cells * 2).div_ceil(3)).map(|k| run.archive[k].id).collect();
            run.archive.retain(|a| keep.contains(&a.id));
            run.reach = 0.;
            if run.archive.len() == set.cells {
                run.reach = (0..run.archive.len()).into_par_iter().map(|i| (i + 1..run.archive.len())
                    .map(|j| apart(&run.archive[i].x, &run.archive[j].x)).fold(f64::INFINITY, f64::min)).reduce(|| f64::INFINITY, f64::min);
            }
        }
        let goal = set.games * (run.epoch as u64 + 1) / set.epochs as u64;
        while run.played < goal {
            let order = ranked(&run.archive);
            // A third of the parents come evenly from all cells, the others from the strong end, a handful of plans on average.
            let parent = |r: &mut Random| {
                let n = order.len();
                if coin(r, 1. / 3.) { order[r.index(n)] } else { order[((-6. * sim_core::libm::log(1. - r.draw())) as usize).min(n - 1)] }
            };
            let kids: Vec<(Alliance, Vec<u32>, String)> = (0..BATCH).map(|_| {
                if coin(&mut r, 0.1) && !set.single { return (random(set.arm, &mut r), vec![], "fresh".into()) }
                let (a, b) = (parent(&mut r), parent(&mut r));
                let (a, b) = (&run.archive[a], &run.archive[b]);
                let (p, op) = mutate(set.arm, &mut r, &a.plan, &b.plan, set.single);
                (p, vec![a.id, b.id], op)
            }).collect();
            let mut kids: Vec<Elite> = kids.into_iter().map(|(plan, parents, op)| {
                debug_assert!(plan.valid());
                run.next += 1;
                Elite { id: run.next - 1, plan, m: vec![], x: [0.; WIDTH], parents, op, epoch: run.epoch }
            }).collect();
            run.played += kids.par_iter_mut().map(|k| e.extend(k, LADDER[0])).sum::<u64>();
            // Every newcomer meets the plan that behaves most like it.
            let home = |k: &Elite, a: &[Elite]| a.iter().enumerate().map(|(i, x)| (apart(&k.x, &x.x), i)).min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1))).unwrap();
            for (n, slack) in [(1, 4.), (2, 1.)] {
                let on: Vec<Option<usize>> = kids.iter().map(|k| {
                    let (d, i) = home(k, &run.archive);
                    let have = LADDER[n - 1];
                    let rival = &run.archive[i];
                    (k.m.len() == have && (d <= run.reach || set.single) && k.mean(have) > rival.mean(have) - slack).then_some(i)
                }).collect();
                let mut need = vec![false; run.archive.len()];
                on.iter().flatten().for_each(|&i| need[i] = true);
                let to = LADDER[n];
                run.played += kids.par_iter_mut().zip(&on).map(|(k, on)| if on.is_some() { e.extend(k, to) } else { 0 }).sum::<u64>();
                run.played += run.archive.par_iter_mut().zip(need).map(|(a, on)| if on { e.extend(a, to) } else { 0 }).sum::<u64>();
            }
            // To open a new cell a plan must be better than the weakest quarter on the first fixtures.
            let bar = { let mut v: Vec<f64> = run.archive.iter().map(|a| a.mean(LADDER[0])).collect(); v.sort_by(f64::total_cmp); v[v.len() / 4] };
            for k in kids {
                if k.mean(LADDER[0]) < bar { continue }
                let (d, i) = home(&k, &run.archive);
                let n = k.m.len().min(run.archive[i].m.len());
                let fresh = d > run.reach && !set.single;
                // A cell changes hands only after the full ladder on the same fixtures.
                let wins = !fresh && n == LADDER[2] && k.mean(n) > run.archive[i].mean(n);
                if !fresh && !wins { continue }
                lines += &serde_json::json!({"id": k.id, "epoch": k.epoch, "games": run.played, "parents": k.parents, "op": k.op,
                    "mean": k.mean(usize::MAX), "pairs": k.m.len(), "replaces": wins.then(|| run.archive[i].id), "x": k.x.to_vec(), "plan": k.plan}).to_string();
                lines.push('\n');
                if wins { run.archive[i] = k } else { run.archive.push(k) }
            }
            run.played += trim(&mut run.archive, set.cells, &mut run.reach, Some(&e));
        }
        // The leader of the epoch, and its margin against the fixed reference.
        run.played += settle(&mut run.archive, &e, FINAL);
        let top = &run.archive[ranked(&run.archive)[0]];
        run.hall.push(top.plan.clone());
        let c = control(&top.plan);
        let [(mean, ci), (loops, ci2)] = [0, 1].map(|n| crate::play::interval(&(0..40).into_par_iter().map(|k| duel(Goal::Match, &c, &reference[n], MONITOR + k).0).collect::<Vec<f64>>()));
        let row = serde_json::json!({"epoch": run.epoch, "games": run.played, "seconds": clock.elapsed().as_secs_f64(), "leader": top.id, "leader_mean": top.mean(usize::MAX),
            "v_cycle": mean, "ci95": ci, "v_loops": loops, "ci95_loops": ci2, "cells": run.archive.len(), "reach": run.reach, "changed": lines.lines().count()});
        println!("{row}");
        run.curve.push(row);
        run.rng = r.0;
        run.epoch += 1;
        fs::OpenOptions::new().create(true).append(true).open(&log).unwrap().write_all(lines.as_bytes()).unwrap();
        save(&dir.join("curve.json"), serde_json::to_string_pretty(&run.curve).unwrap());
        save(&state, serde_json::to_string(&run).unwrap());
    }
    let o = ranked(&run.archive);
    let best: Vec<&Elite> = o.iter().take(FINAL).map(|&k| &run.archive[k]).collect();
    save(&dir.join("finalists.json"), serde_json::to_string_pretty(&best).unwrap())
}
pub fn archive(dir: &str) -> Vec<Elite> {
    let r: Run = serde_json::from_str(&fs::read_to_string(Path::new(dir).join("state.json")).unwrap()).unwrap();
    let o = ranked(&r.archive);
    o.into_iter().map(|k| r.archive[k].clone()).collect()
}

/// How much of an archive is play: plans that beat three parked robots and the plain loops on fixed fixtures, and how far apart
/// the best ones are. Also how many cells of a partition cut from the random start alone the same plans would fill.
pub fn spread(dir: &str) -> serde_json::Value {
    let a = archive(dir);
    let refs = ["idle", "loops"].map(|n| crate::tools::load(n).unwrap());
    let m: Vec<[f64; 2]> = a.par_iter().map(|e| {
        let c = control(&e.plan);
        [0, 1].map(|k| (0..8).map(|n| duel(Goal::Match, &c, &refs[k], MONITOR + 100 + n).0).sum::<f64>() / 8.)
    }).collect();
    let mut good: Vec<usize> = (0..a.len()).collect();
    good.sort_by(|&i, &j| m[j][1].total_cmp(&m[i][1]));
    let mut d: Vec<f64> = vec![];
    let top = &good[..good.len().min(50)];
    for (k, &i) in top.iter().enumerate() { for &j in &top[k + 1..] { d.push(apart(&a[i].x, &a[j].x)) } }
    d.sort_by(f64::total_cmp);
    let text = fs::read_to_string(Path::new(dir).join("start-played.json")).unwrap();
    let start: Vec<(Vec<f64>, Vec<f64>)> = serde_json::from_str(&text).unwrap();
    let mut centres: Vec<Behaviour> = vec![start[0].1.clone().try_into().unwrap()];
    let all: Vec<Behaviour> = start.iter().map(|s| s.1.clone().try_into().unwrap()).collect();
    let mut gap: Vec<f64> = all.iter().map(|x| apart(x, &centres[0])).collect();
    while centres.len() < 300.min(all.len()) {
        let k = (0..all.len()).max_by(|&i, &j| gap[i].total_cmp(&gap[j])).unwrap();
        centres.push(all[k]);
        for (g, x) in gap.iter_mut().zip(&all) { *g = g.min(apart(x, &all[k])) }
    }
    let cell = |x: &Behaviour| (0..centres.len()).min_by(|&i, &j| apart(x, &centres[i]).total_cmp(&apart(x, &centres[j]))).unwrap();
    let count = |it: &[usize]| it.iter().map(|&i| cell(&a[i].x)).collect::<std::collections::BTreeSet<_>>().len();
    let beat: Vec<usize> = (0..a.len()).filter(|&i| m[i][0] > 0.).collect();
    serde_json::json!({"plans": a.len(), "beat idle": beat.len(), "within 30 of the loops": m.iter().filter(|x| x[1] > -30.).count(), "beat the loops": m.iter().filter(|x| x[1] > 0.).count(),
        "v loops, best first": good.iter().step_by(5).map(|&i| m[i][1].round()).collect::<Vec<_>>(),
        "distance within the best 50, p10 p50 p90": ([0.1f64, 0.5, 0.9].iter().map(|p| (d[((d.len() - 1) as f64 * p) as usize] * 100.).round() / 100.).collect::<Vec<_>>()),
        "300 cells cut from the random start: filled by plans that beat idle": count(&beat), "filled by the best 50": count(top)})
}
