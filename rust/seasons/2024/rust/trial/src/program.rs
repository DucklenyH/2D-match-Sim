//! Robots that run short looping programs of basic commands (COMMANDS.md). The interpreter carries orders out as given.
//! It names no strategy, and it never changes an order because another one would pay more.
use super::*;
use serde::{Deserialize, Serialize};

/// What a robot did, per match: shares of time in the own wing, midfield and far wing; notes from the floor and from the
/// source; speaker and amp scores; notes released; own releases that a partner picked up; seconds touching an opponent;
/// seconds on a chain; opponents' releases taken; share of time at rest; share of time in the amp-side half.
pub const MEASURES: usize = 14;
pub const BEHAVIOUR: [&str; MEASURES] = ["own wing", "midfield", "far wing", "floor", "source", "speaker", "amp", "released",
    "handed over", "contact s", "hang s", "stolen", "at rest", "amp half"];
pub const SHARED: usize = 3;
pub const BLOCKS_MAX: usize = 3;
pub const STEPS_MAX: usize = 5;
/// The places the simulator already had, for the comparison arm.
pub const KNOWN: usize = NEAR.len() + FAR.len() + LANDINGS.len() + WAITS.len() + BLOCKS.len();
pub fn known(k: usize) -> V {
    *NEAR.iter().chain(&FAR).chain(&LANDINGS).chain(&WAITS).chain(&BLOCKS).nth(k).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Foe { Near, NearShared(usize), Armed, Empty, Slot(usize) }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Anchor { Fixed(V), Shared(usize), Me, Mate(usize), Foe(Foe), Note, Aim }
/// Everything in the alliance's own frame.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Place {
    At(V),
    Shared(usize),
    Known(usize),
    By(Anchor, V),
    /// Share of the way from the first to the second.
    Between(Anchor, Anchor, f64),
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Chain { Number(usize), Nearest, Mate }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cmd {
    // Prebuilt, both arms. `share`: also go for a note that a partner is already collecting.
    Floor { share: bool },
    Source,
    Collect { share: bool },
    Speaker { min: f64 },
    Amp,
    Climb(Chain),
    Trap(Chain),
    Park,
    /// The defending driver the simulator already had: knows protected places, lets go of pins, expects its opponent's way.
    Defend(Foe),
    // Generic, arm H.
    Go(Place),
    Stay(Place),
    Take { at: Place, r: f64 },
    Release { to: Place, legal: bool },
    ShootHere,
    Contest(Foe),
    // Existing jobs at fixed places, arm F.
    Near(usize),
    Far(usize),
    PassTo(usize),
    Meet(usize),
    WaitAt(usize),
    Block(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum What { Note, Mate, Foe }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Test {
    TimeLeft(f64),
    Holding,
    MateHolds,
    FoeHolds,
    Lead(f64),
    Bank(u32),
    Amplified,
    Within { what: What, of: Place, r: f64 },
    Since(f64),
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cond { pub not: bool, pub test: Test }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step { pub cmd: Cmd, pub only_if: Option<Cond>, pub until: Option<Cond>, pub limit: f64 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Block { pub from: Option<Cond>, pub steps: Vec<Step> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Program { pub start: usize, pub key: Key, pub blocks: Vec<Block> }
/// Roles choose their robot in turn: the best one left by this property.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Key { Slot, Speed, Range, Amp, Climb }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Amplify { pub armed: usize, pub within: f64, pub wait: f64 }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct High { pub from: f64, pub chain: Option<usize> }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feed { pub keep: usize, pub until: f64 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Alliance {
    pub robots: [Program; 3],
    pub shared: [V; SHARED],
    pub amplify: Option<Amplify>,
    pub high: Option<High>,
    pub feed: Option<Feed>,
}
#[derive(Clone, Copy, Default)]
struct Run { block: usize, step: usize, since: f64, entered: f64, active: bool, look: f64, origin: V }
#[derive(Clone, Copy, Default)]
pub struct Crew { run: [Run; 3], robot: [usize; 3], full: Option<f64> }

impl Alliance {
    pub fn valid(&self) -> bool {
        self.robots.iter().all(|p| p.start < 4 && (1..=BLOCKS_MAX).contains(&p.blocks.len()) && p.blocks[0].from.is_none()
            && p.blocks[1..].iter().all(|b| b.from.is_some()) && p.blocks.iter().all(|b| (1..=STEPS_MAX).contains(&b.steps.len())))
    }
}
impl<'a> World<'a> {
    pub fn programmed(&self, side: usize) -> bool {
        matches!(self.control[side], Control::Program(_))
    }
    /// Controllers that may order a pickup of an own note still in the air.
    pub(super) fn ahead(&self, side: usize) -> bool {
        self.joint(side) || self.programmed(side)
    }
    fn alliance(&self, side: usize) -> &'a Alliance {
        let Control::Program(a) = self.control[side] else { unreachable!() };
        a
    }
    /// Robot of each role on this side.
    pub fn crew(&self, side: usize) -> [usize; 3] {
        self.run[side].robot
    }
    /// Who runs which program, and where they start. A start that is taken moves to the next free one.
    pub(super) fn muster(&mut self, side: usize) {
        let a = self.alliance(side);
        let (mut free, mut starts) = ([true; 3], [true; 4]);
        for (role, p) in a.robots.iter().enumerate() {
            let worth = |k: usize| {
                let s = &self.bots[side * 3 + k].rated;
                match p.key {
                    Key::Slot => -(k as f64),
                    Key::Speed => s.speed,
                    Key::Range => s.range,
                    Key::Amp => if s.amp.1 > 0. { -s.amp.0 } else { -99. },
                    Key::Climb => -s.climb.0,
                }
            };
            let mut best = None;
            for k in 0..3 {
                if free[k] && best.is_none_or(|b| worth(k) > worth(b)) { best = Some(k) }
            }
            let k = best.unwrap();
            free[k] = false;
            let i = side * 3 + k;
            self.run[side].robot[role] = i;
            let s = (0..4).map(|n| (p.start + n) % 4).find(|&n| starts[n]).unwrap();
            starts[s] = false;
            self.bots[i].b.p = own(side, STARTS[s]);
            self.stats.chosen[side][START] += 1;
        }
    }
    fn foe(&self, i: usize, f: Foe) -> Option<usize> {
        let side = i / 3;
        let all = (1 - side) * 3..(1 - side) * 3 + 3;
        let near = |p: V, want: Option<bool>| all.clone()
            .filter(|&j| self.bots[j].stage.is_none() && want.is_none_or(|w| self.view(j).note == w))
            .min_by(|&a, &b| self.view(a).p.dist(p).total_cmp(&self.view(b).p.dist(p)));
        let me = self.bots[i].b.p;
        match f {
            Foe::Near => near(me, None),
            Foe::NearShared(k) => near(own(side, self.alliance(side).shared[k]), None),
            Foe::Armed => near(me, Some(true)),
            Foe::Empty => near(me, Some(false)),
            Foe::Slot(k) => Some((1 - side) * 3 + k).filter(|&j| self.bots[j].stage.is_none()),
        }
    }
    fn mate(&self, i: usize, k: usize) -> usize {
        let crew = &self.run[i / 3].robot;
        let role = crew.iter().position(|&x| x == i).unwrap();
        crew[(role + k) % 3]
    }
    /// On the field, not in the own frame.
    /// `me` is where the robot was when its step began: a robot that holds its place does not drift when pushed.
    fn anchor(&self, i: usize, a: Anchor, me: V) -> Option<V> {
        let side = i / 3;
        Some(match a {
            Anchor::Fixed(p) => own(side, p),
            Anchor::Shared(k) => own(side, self.alliance(side).shared[k]),
            Anchor::Me => me,
            Anchor::Mate(k) => self.bots[self.mate(i, k)].b.p,
            Anchor::Foe(f) => self.view(self.foe(i, f)?).p,
            Anchor::Note => self.loose(i, true, |_| true).map(|(_, p)| p)?,
            Anchor::Aim => self.notes.iter().enumerate().rev().find_map(|(k, n)| match n {
                Note::Pass { aim, .. } if self.passer[k].is_some_and(|j| j != i && j / 3 == side) => Some(*aim),
                _ => None,
            })?,
        })
    }
    fn locate(&self, i: usize, p: Place) -> Option<V> {
        self.locate_from(i, p, self.bots[i].b.p)
    }
    fn locate_from(&self, i: usize, p: Place, me: V) -> Option<V> {
        let side = i / 3;
        let at = match p {
            Place::At(p) => own(side, p),
            Place::Shared(k) => own(side, self.alliance(side).shared[k]),
            Place::Known(k) => own(side, known(k)),
            Place::By(a, d) => self.anchor(i, a, me)? + if side == 0 { d } else { v(-d.x, d.y) },
            Place::Between(a, b, f) => { let (a, b) = (self.anchor(i, a, me)?, self.anchor(i, b, me)?); a + (b - a) * f }
        };
        Some(maps()[0].field.clamp(at, 0.2))
    }
    /// The loose note reached soonest: on the floor, or an own throw at its announced spot.
    fn loose(&self, i: usize, share: bool, keep: impl Fn(V) -> bool) -> Option<(usize, V)> {
        let side = i / 3;
        let map = &maps()[self.bots[i].s.tall as usize].field;
        let mut best = None;
        for (k, n) in self.notes.iter().enumerate() {
            let a = match *n {
                Note::Floor(a) => a,
                Note::Pass { aim, .. } if self.passer[k].is_some_and(|j| j / 3 == side) => aim,
                _ => continue,
            };
            // G405: hands off notes in the far wing during AUTO.
            if self.auto() && own(side, a).x > L - WING || fit(map, a).dist(a) >= R + 0.15 || !keep(a) { continue }
            if !share && (side * 3..side * 3 + 3).any(|j| j != i && self.bots[j].job.is_some_and(|q| q.act == PICK && q.target == k)) { continue }
            let d = self.bots[i].b.p.dist(a);
            if best.is_none_or(|(x, _, _)| d < x) { best = Some((d, k, a)) }
        }
        best.map(|(_, k, a)| (k, a))
    }
    fn within(&self, i: usize, what: What, of: V, r: f64) -> bool {
        let side = i / 3;
        match what {
            What::Note => self.notes.iter().any(|n| matches!(n, Note::Floor(a) if a.dist(of) < r)),
            What::Mate => (side * 3..side * 3 + 3).any(|j| j != i && self.bots[j].b.p.dist(of) < r),
            What::Foe => ((1 - side) * 3..(1 - side) * 3 + 3).any(|j| self.view(j).p.dist(of) < r),
        }
    }
    fn holds(&self, i: usize, c: &Cond, since: f64) -> bool {
        let side = i / 3;
        let yes = match c.test {
            Test::TimeLeft(s) => self.rem() < s,
            Test::Holding => self.bots[i].note.is_some(),
            Test::MateHolds => (side * 3..side * 3 + 3).any(|j| j != i && self.bots[j].note.is_some()),
            Test::FoeHolds => ((1 - side) * 3..(1 - side) * 3 + 3).any(|j| self.view(j).note),
            Test::Lead(x) => { let s = self.score(); s[side] - s[1 - side] > x }
            Test::Bank(n) => self.bank[side] >= n,
            Test::Amplified => self.amplified(side, self.t()),
            Test::Within { what, of, r } => self.locate(i, of).is_some_and(|p| self.within(i, what, p, r)),
            Test::Since(s) => self.t() - since > s,
        };
        yes != c.not
    }
    fn make(&self, i: usize, act: usize, target: usize, p: V, aux: V, prob: f64) -> Cand {
        Cand { by: i, act, target, p, aux, prob, time: self.travel(i, p), x: [0.; FEATURES] }
    }
    /// The order a command means now, if the robot can carry it out.
    fn order(&self, i: usize, cmd: Cmd) -> Option<Cand> {
        let me = &self.bots[i];
        let (side, s, tele) = (me.side, &me.s, !self.auto());
        let map = &maps()[s.tall as usize].field;
        let here = fit(map, me.b.p + me.b.vel * (me.b.vel.len() / (2. * s.accel)));
        let (armed, empty) = (me.note.is_some(), me.note.is_none());
        let simple = |act, k, p| Some(self.make(i, act, k, p, V::ZERO, 1.));
        let pick = |n: Option<(usize, V)>| n.filter(|_| empty).map(|(k, a)| self.make(i, PICK, k, fit(map, a), a, s.floor.1));
        let taken = |p: V, act: usize| (side * 3..side * 3 + 3).any(|j| j != i && self.bots[j].job.is_some_and(|q| q.act == act && q.p.dist(p) < 0.8));
        let source = || {
            if !(empty && tele) { return None }
            if physics().ground >= 0. {
                if self.supply[side] == 0 && self.lying(side, |_| false).is_none() { return None }
                let c = self.make(i, SOURCE, 0, fit(map, own(side, CHUTE)), V::ZERO, s.floor.1);
                return Some(Cand { time: c.time + physics().ground / 2., ..c })
            }
            if self.supply[side] == 0 { return None }
            let c = [0, 1].map(|k| self.make(i, SOURCE, k, own(side, source_lane(k)), V::ZERO, 0.97));
            let cost = |c: &Cand| c.time + if taken(c.p, SOURCE) { 9. } else { 0. };
            Some(if cost(&c[1]) < cost(&c[0]) { c[1] } else { c[0] })
        };
        let shot = |act, k, p: V| {
            let q = self.shot_p(i, p);
            (self.may_enter_wing(side, p) && q > 0.02).then(|| self.make(i, act, k, p, V::ZERO, q))
        };
        let chain = |c: Chain, act: usize| {
            if !tele || me.stage.is_some() { return None }
            let up = |j: usize| { let o = &self.bots[j]; o.stage.map(|x| (x.0, x.1)).or(o.job.filter(|q| matches!(q.act, CLIMB | TRAP)).map(|q| (q.target / 2, q.target % 2))) };
            let mates: Vec<(usize, usize)> = (side * 3..side * 3 + 3).filter(|&j| j != i).filter_map(up).collect();
            let all = (0..6).filter(|k| !mates.contains(&(k / 2, k % 2))).filter(|k| match c {
                Chain::Number(n) => k / 2 == n,
                Chain::Nearest => true,
                Chain::Mate => mates.iter().any(|m| m.0 == k / 2),
            }).filter(|k| act == CLIMB || !self.traps[side][k / 2]);
            all.map(|k| {
                let shared = (side * 3..side * 3 + 3).any(|j| self.bots[j].stage.is_some_and(|x| x.0 == k / 2));
                let q = s.climb.1 * if shared { 0.88 } else { 1. } * if act == TRAP { s.trap } else { 1. };
                self.make(i, act, k, own(side, climb_place(k / 2, k % 2)), V::ZERO, q)
            }).min_by(|a, b| a.time.total_cmp(&b.time))
        };
        let throw = |to: V, legal: bool, target: usize| {
            if empty { return None }
            let max = physics().pass_max;
            let mut from = here;
            if from.dist(to) > max { from = to + (from - to).unit() * max }
            let wing = own(side, to).x < WING;
            if legal && wing && !self.may_enter_wing(side, from) {
                let edge = if tele { L - WING - R - 0.1 } else { WING + R - 0.1 };
                from = v(own(side, v(edge, 0.)).x, from.y);
            }
            from = fit(map, from);
            (from.dist(to) <= max + 0.3 && (!legal || !wing || self.may_enter_wing(side, from)))
                .then(|| self.make(i, PASS, target, from, to, 1.))
        };
        let guard = |j: Option<usize>, plain: bool| {
            let j = j.filter(|&j| self.bots[j].stage.is_none() && (self.pressure.on || self.pin[i][j].0 < 4.))?;
            let p = if self.pressure.on { self.intercept(i, j, plain).0 } else { self.view(j).p };
            Some(self.make(i, DEFEND, j % 3, fit(map, p), v(0., plain as u8 as f64), 1.))
        };
        match cmd {
            Cmd::Floor { share } => pick(self.loose(i, share, |_| true)),
            Cmd::Source => source(),
            Cmd::Collect { share } => match (pick(self.loose(i, share, |_| true)), source()) {
                (Some(a), Some(b)) => Some(if a.time + s.floor.0 <= b.time + if physics().ground >= 0. { s.floor.0 } else { s.source } { a } else { b }),
                (a, b) => a.or(b),
            },
            Cmd::Speaker { min } => {
                if empty { return None }
                let all: Vec<Cand> = NEAR.iter().enumerate().filter_map(|(k, &p)| shot(NEAR_, k, own(side, p)))
                    .chain(FAR.iter().enumerate().filter_map(|(k, &p)| shot(FAR_, k, own(side, p))))
                    .chain(shot(FAR_, FAR.len(), here))
                    // And a fan of other places, so that a robot with a long shot need not drive up to a named spot.
                    .chain((0..70).filter_map(|n| {
                        let (r, a) = (1.9 + 0.7 * (n / 7) as f64, (n % 7) as f64 * 0.35 - 1.05);
                        let p = own(side, SPEAKER + v(sim_core::math::cos(a), sim_core::math::sin(a)) * r);
                        let q = fit(map, p);
                        (q.dist(p) < 1e-9).then(|| shot(FAR_, FAR.len() + 1, p)).flatten()
                    })).collect();
                let free = |c: &&Cand| !taken(c.p, NEAR_) && !taken(c.p, FAR_);
                all.iter().filter(|c| c.prob >= min).filter(free).min_by(|a, b| a.time.total_cmp(&b.time))
                    .or_else(|| all.iter().filter(free).max_by(|a, b| a.prob.total_cmp(&b.prob)))
                    .or_else(|| all.iter().max_by(|a, b| a.prob.total_cmp(&b.prob))).copied()
            }
            Cmd::Amp => (armed && s.amp.1 > 0.).then(|| self.make(i, AMP_, 0, own(side, AMP), V::ZERO, s.amp.1)),
            Cmd::Climb(c) => chain(c, CLIMB),
            Cmd::Trap(c) => if armed && s.trap > 0. { chain(c, TRAP) } else { None },
            Cmd::Park => {
                if !tele { return None }
                let mut p = own(side, me.b.p);
                for _ in 0..200 {
                    if on_stage_zone(p) { break }
                    p = p + (CORE - p).unit() * 0.1;
                }
                simple(PARK, 0, fit(map, own(side, p)))
            }
            Cmd::Go(p) => simple(GO, 0, fit(map, self.locate(i, p)?)),
            Cmd::Stay(p) => simple(STAY, 0, fit(map, self.locate(i, p)?)),
            Cmd::Take { at, r } => { let c = self.locate(i, at)?; pick(self.loose(i, true, |a| a.dist(c) < r)) }
            Cmd::Release { to, legal } => throw(self.locate(i, to)?, legal, LANDINGS.len()),
            Cmd::ShootHere => if armed { shot(FAR_, FAR.len(), here) } else { None },
            Cmd::Contest(f) => guard(self.foe(i, f), true),
            Cmd::Defend(f) => if tele { guard(self.foe(i, f), false) } else { None },
            Cmd::Near(k) => if armed { shot(NEAR_, k, own(side, NEAR[k])) } else { None },
            Cmd::Far(k) => if armed { shot(FAR_, k, own(side, FAR[k])) } else { None },
            Cmd::PassTo(k) => throw(own(side, LANDINGS[k]), true, k).filter(|c| c.p.dist(c.aux) > 1.5),
            Cmd::Meet(k) => simple(STAY, 0, fit(map, own(side, LANDINGS[k]))),
            Cmd::WaitAt(k) => simple(STAY, 0, own(side, WAITS[k])),
            Cmd::Block(k) => if tele { simple(STAY, 0, own(side, BLOCKS[k])) } else { None },
        }
    }
    pub(super) fn run_programs(&mut self, side: usize) {
        for role in 0..3 {
            let i = self.run[side].robot[role];
            if self.open(i) { self.advance(side, role, i) }
        }
    }
    fn advance(&mut self, side: usize, role: usize, i: usize) {
        let program = &self.alliance(side).robots[role];
        let t = self.t();
        let mut run = self.run[side].run[role];
        while let Some(next) = program.blocks.get(run.block + 1)
            && self.holds(i, next.from.as_ref().unwrap(), run.entered) {
            run = Run { block: run.block + 1, entered: t, ..Run::default() };
            self.halt(i);
        }
        let steps = &program.blocks[run.block].steps;
        let hanging = self.bots[i].stage.is_some();
        if run.active {
            let s = &steps[run.step];
            let climb = matches!(s.cmd, Cmd::Climb(_) | Cmd::Trap(_));
            let up = climb && hanging;
            // Hanging has no time limit: only `until` or the next block ends it.
            let stop = s.until.is_some_and(|c| self.holds(i, &c, run.since)) || !up && t - run.since > s.limit;
            // An opponent that hangs is out of reach.
            let stop = stop || self.bots[i].job.is_some_and(|j| j.act == DEFEND && self.bots[(1 - side) * 3 + j.target].stage.is_some());
            if !stop && (self.bots[i].job.is_some() || up) {
                if t >= run.look && let Cmd::Go(p) | Cmd::Stay(p) = s.cmd && matches!(p, Place::By(..) | Place::Between(..)) {
                    run.look = t + 0.2;
                    match self.locate_from(i, p, run.origin) {
                        Some(p) => {
                            let p = fit(&maps()[self.bots[i].s.tall as usize].field, p);
                            if let Some(j) = &mut self.bots[i].job { j.p = p }
                        }
                        None => self.halt(i),
                    }
                }
                // Without the contact model nobody else keeps a defender's aim up to date.
                if t >= run.look && !self.pressure.on && let Some(j) = self.bots[i].job && j.act == DEFEND {
                    run.look = t + 0.2;
                    let o = self.view((1 - side) * 3 + j.target);
                    let p = fit(&maps()[self.bots[i].s.tall as usize].field, o.p + o.vel * 0.4);
                    self.bots[i].job.as_mut().unwrap().p = p
                }
                self.run[side].run[role] = run;
                return;
            }
            self.halt(i);
            run.active = false;
            run.step = (run.step + 1) % steps.len();
        }
        if t >= run.look {
            let mut found = None;
            for n in 0..steps.len() {
                let k = (run.step + n) % steps.len();
                let s = &steps[k];
                if s.only_if.is_some_and(|c| !self.holds(i, &c, run.entered)) || s.until.is_some_and(|c| self.holds(i, &c, t)) { continue }
                if let Some(c) = self.order(i, s.cmd) { found = Some((k, c)); break }
            }
            if let Some((k, c)) = found {
                run = Run { step: k, since: t, active: true, look: t + 0.2, origin: self.bots[i].b.p, ..run };
                self.say(i, || format!("[{}.{}] {:?}", run.block, k, steps[k].cmd));
                self.dispatch(i, c);
            } else {
                // Nothing it could do. Look again soon.
                run.look = t + 0.25
            }
        }
        self.run[side].run[role] = run
    }
    fn halt(&mut self, i: usize) {
        if let Some(j) = self.bots[i].job.take() { self.stats.cut[i / 3][j.act] += 1 }
    }
    /// G404 and G414: a note sent into the own wing from too far away.
    pub(super) fn long_throw(&mut self, i: usize, from: V, to: V) {
        let side = i / 3;
        if own(side, to).x < WING && !self.may_enter_wing(side, from) {
            let (kind, n) = if self.auto() { (7, 5.) } else if self.stats.fouls[side][6] == 0 { (6, 2.) } else { (6, 7.) };
            self.foul(i, kind, n)
        }
    }
    pub(super) fn program_humans(&mut self, side: usize) {
        let a = self.alliance(side);
        let t = self.t();
        let live = self.bank[side] >= 2 && !self.amplified(side, t);
        if !live { self.run[side].full = None }
        if live {
            let since = *self.run[side].full.get_or_insert(t);
            if let Some(r) = a.amplify {
                let armed = self.bots[side * 3..side * 3 + 3].iter().filter(|b| b.note.is_some() && b.b.p.dist(own(side, SPEAKER)) < r.within).count();
                if armed >= r.armed || t - since > r.wait { self.press(side) }
            }
        }
        if let Some(f) = a.feed && self.rem() > f.until { self.stock(side, f.keep, true) }
        // Where notes only come over the floor, one is thrown in for a robot on its way.
        if physics().ground >= 0. {
            let at = own(side, CHUTE);
            let n = self.bots[side * 3..side * 3 + 3].iter().filter(|b| b.job.is_some_and(|j| j.act == SOURCE) && b.b.p.dist(at) < 4.).count();
            if n > 0 { self.stock(side, n, false) }
        }
        if self.rem() <= 20. {
            if self.throw[side].is_some() {
                self.thrown(side)
            } else if let Some(h) = a.high && self.rem() <= h.from && self.high[side] > 0 {
                let count = |k: usize| self.bots[side * 3..side * 3 + 3].iter().filter(|b| b.stage.is_some_and(|s| s.0 == k)).count();
                let best = (0..3).filter(|&k| !self.lit[side][k] && count(k) > 0).max_by_key(|&k| count(k));
                let k = match h.chain { Some(k) => Some(k).filter(|&k| !self.lit[side][k]), None => best };
                if let Some(k) = k { self.toss(side, k) }
            }
        }
    }
    /// Ten ticks of behaviour. Looks only.
    pub(super) fn describe(&mut self) {
        for i in 0..6 {
            let b = &self.bots[i];
            let p = own(b.side, b.b.p);
            let (touch, up, still) = (b.touched, b.stage.is_some(), self.pace(i) < 0.3);
            let m = &mut self.stats.behaviour[i];
            let share = 10. / TICKS as f64;
            m[if p.x < WING { 0 } else if p.x < L - WING { 1 } else { 2 }] += share;
            if touch { m[9] += 10. * DT }
            if up { m[10] += 10. * DT }
            if still && !up { m[12] += share }
            if p.y > W / 2. { m[13] += share }
        }
    }
}
