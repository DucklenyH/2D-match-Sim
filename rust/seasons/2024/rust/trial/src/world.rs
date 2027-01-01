//! Rules, physics and the choices open to each robot. No preferences live here:
//! candidates are removed only when illegal or physically impossible.
use crate::{Spec, control::Control, field::*, joint::{self, Actor, Who}, pressure::{self, Pressure}};
use sim_core::traffic::{Driver, steer_in};
use sim_core::*;

#[path = "program.rs"]
pub mod program;

pub const DT: f64 = 0.05;
pub const AUTO: usize = 300;
pub const GAP: usize = 60;
pub const TICKS: usize = AUTO + GAP + 2700;
/// Seconds between two notes handed in by one human (estimate).
pub const FEED: f64 = 1.3;
/// Uncertain physics, changed for both sides by sensitivity tests only.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Physics {
    pub feed: f64,
    pub scatter: f64,
    pub range: f64,
    pub aim: f64,
    pub speed: f64,
    /// Top speed of a robot whose centre is between the two wings, as a share of its normal top speed.
    pub mid_slow: f64,
    /// Robots without an amp mechanism get a modest one, `crate::ADDED_AMP`. Left out of files when off.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub all_amp: bool,
    /// Mean distance in metres that a passed note rolls on after it touches down. See `World::ground`. Left out of files when off.
    #[serde(skip_serializing_if = "zero")]
    pub roll: f64,
    /// Mean distance in metres that a passed note bounces off a robot it lands on or rolls into.
    #[serde(skip_serializing_if = "zero")]
    pub bounce: f64,
    /// Seconds a passer needs on top of its aiming time, for every pass.
    #[serde(skip_serializing_if = "zero")]
    pub throw: f64,
    /// Acceleration, source time, amp time and climb time as shares of the roster's.
    #[serde(skip_serializing_if = "one")]
    pub accel: f64,
    #[serde(skip_serializing_if = "one")]
    pub source: f64,
    #[serde(skip_serializing_if = "one")]
    pub amp_time: f64,
    #[serde(skip_serializing_if = "one")]
    pub climb_time: f64,
    /// Added to the chance of a floor pickup, and to the trap chance of a robot that has one.
    #[serde(skip_serializing_if = "zero")]
    pub floor: f64,
    #[serde(skip_serializing_if = "zero")]
    pub trap: f64,
    /// Longest throw to the carpet in metres, and what is left of a shot behind a tall and behind a low opponent.
    pub pass_max: f64,
    pub shade: [f64; 2],
    /// All robots count as low ones for touching a note in flight. `tall` then only decides where a robot can drive.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub level: bool,
    /// What-if only: the first third pick of each side is a full-height blocker that no shot gets past.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub blocker: bool,
    /// One maths library on every machine, see `sim_core::math`.
    #[serde(default)]
    pub math: bool,
    /// How near an opponent must be to stand in the way of a shot, in metres.
    pub shade_reach: f64,
    /// Seconds of slowed driving to collect a note at the source, where people then throw notes to the floor and nobody hands
    /// any to a robot. Below 0: robots stop at the source and are handed a note, as before.
    pub ground: f64,
    /// Seconds of a whole trap try once lined up, climb included. 0: three seconds on top of the climb.
    #[serde(skip_serializing_if = "zero")]
    pub trap_time: f64,
    /// Defender, opposing traffic and touchable passes (`pressure.rs`).
    #[serde(skip_serializing_if = "Pressure::off")]
    pub pressure: Pressure,
}
fn zero(x: &f64) -> bool {
    *x == 0.
}
fn one(x: &f64) -> bool {
    *x == 1.
}
impl Default for Physics {
    fn default() -> Self { Self::NORMAL }
}
impl Physics {
    pub const NORMAL: Physics = Physics { feed: FEED, scatter: 1., range: 0., aim: 1., speed: 1., mid_slow: 1., all_amp: false, roll: 0., bounce: 0., throw: 0.,
        accel: 1., source: 1., amp_time: 1., climb_time: 1., floor: 0., trap: 0., pass_max: PASS_MAX, shade: [0.35, 0.7], level: false, blocker: false, math: false, shade_reach: 1.5, ground: -1., trap_time: 0., pressure: Pressure::OFF };
}
const OPTIONS: [&str; 31] = ["TRIAL_FEED", "TRIAL_SCATTER", "TRIAL_RANGE", "TRIAL_AIM", "TRIAL_SPEED", "TRIAL_MID_SLOW", "TRIAL_ALL_AMP", "TRIAL_ROLL", "TRIAL_BOUNCE", "TRIAL_THROW",
    "TRIAL_PRESSURE", "TRIAL_PRESSURE_REACT", "TRIAL_PRESSURE_HOLD", "TRIAL_PRESSURE_STAY", "TRIAL_PRESSURE_SLIP", "TRIAL_PRESSURE_BLOCK",
    "TRIAL_ACCEL", "TRIAL_SOURCE", "TRIAL_AMP_TIME", "TRIAL_CLIMB_TIME", "TRIAL_FLOOR", "TRIAL_TRAP", "TRIAL_PASS_MAX", "TRIAL_SHADE_TALL", "TRIAL_SHADE_LOW", "TRIAL_SHADE_REACH", "TRIAL_GROUND", "TRIAL_TRAP_TIME", "TRIAL_LEVEL", "TRIAL_BLOCKER", "TRIAL_MATH"];
/// The name back if it looks like a physics option and would not be read as one.
pub(crate) fn unknown_option(name: &str) -> Option<&str> {
    let big = name.to_uppercase();
    // Windows reads names in any case.
    let read = if cfg!(windows) { big.as_str() } else { name };
    (big.starts_with("TRIAL_") && !OPTIONS.contains(&read)).then_some(name)
}
pub fn physics() -> &'static Physics {
    static P: std::sync::OnceLock<Physics> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        // A misspelt name must not leave the game normal unnoticed.
        for (name, _) in std::env::vars_os() {
            if let Some(n) = unknown_option(&name.to_string_lossy()) { panic!("{n} is not a physics option. Known: {}", OPTIONS.join(", ")) }
        }
        let get = |k: &str, d: f64| std::env::var(k).map_or(d, |v| v.parse().expect("number"));
        let p = Physics {
            feed: get("TRIAL_FEED", FEED),
            scatter: get("TRIAL_SCATTER", 1.),
            range: get("TRIAL_RANGE", 0.),
            aim: get("TRIAL_AIM", 1.),
            speed: get("TRIAL_SPEED", 1.),
            mid_slow: get("TRIAL_MID_SLOW", 1.),
            all_amp: match get("TRIAL_ALL_AMP", 0.) { 0. => false, 1. => true, _ => panic!("TRIAL_ALL_AMP is 0 or 1") },
            roll: get("TRIAL_ROLL", 0.),
            bounce: get("TRIAL_BOUNCE", 0.),
            throw: get("TRIAL_THROW", 0.),
            accel: get("TRIAL_ACCEL", 1.),
            source: get("TRIAL_SOURCE", 1.),
            amp_time: get("TRIAL_AMP_TIME", 1.),
            climb_time: get("TRIAL_CLIMB_TIME", 1.),
            floor: get("TRIAL_FLOOR", 0.),
            trap: get("TRIAL_TRAP", 0.),
            pass_max: get("TRIAL_PASS_MAX", PASS_MAX),
            shade: [get("TRIAL_SHADE_TALL", 0.35), get("TRIAL_SHADE_LOW", 0.7)],
            level: get("TRIAL_LEVEL", 0.) == 1.,
            blocker: get("TRIAL_BLOCKER", 0.) == 1.,
            math: get("TRIAL_MATH", 0.) == 1.,
            shade_reach: get("TRIAL_SHADE_REACH", 1.5),
            ground: get("TRIAL_GROUND", -1.),
            trap_time: get("TRIAL_TRAP_TIME", 0.),
            pressure: Pressure::read(),
        };
        assert!([p.accel, p.source, p.amp_time].iter().all(|x| (0.2..=5.).contains(x)) && (0. ..=5.).contains(&p.climb_time), "time and acceleration factors run from 0.2 to 5");
        assert!((0. ..=16.).contains(&p.pass_max) && p.shade.iter().all(|x| (0. ..=1.).contains(x)), "TRIAL_PASS_MAX 0 to 16 m, TRIAL_SHADE_* 0 to 1");
        assert!((0. ..=3.).contains(&p.roll) && (0. ..=3.).contains(&p.bounce), "TRIAL_ROLL and TRIAL_BOUNCE run from 0 to 3 m");
        assert!((0. ..=15.).contains(&p.throw), "TRIAL_THROW runs from 0 to 15 s");
        assert!(p.mid_slow > 0. && p.mid_slow <= 1., "TRIAL_MID_SLOW runs from above 0 to 1");
        p
    })
}
/// Speed of slowed driving in metres per second (assumed: a careful creep, 40% of a strong robot's top speed).
pub const CREEP: f64 = 2.;
/// Where a note dropped through the source lands, in the own frame.
pub const CHUTE: V = v(14.7, 1.3);
pub fn at_chute(p: V) -> bool {
    p.dist(CHUTE) < 1.5 || v(L - p.x, p.y).dist(CHUTE) < 1.5
}
/// Handling time of a climb with a trap.
pub fn trap_left(climb: f64) -> f64 {
    let t = physics().trap_time;
    if t > 0. { t.max(climb) } else { climb + 3. }
}
/// Between the two wings. The same for both sides.
pub fn midfield(p: V) -> bool {
    p.x > WING && p.x < L - WING
}
/// Rated time of a straight drive from rest to rest, with the slower midfield if it is on.
pub fn ride(speed: f64, accel: f64, a: V, b: V) -> f64 {
    let mid = physics().mid_slow;
    if mid != 1. {
        return slowed(speed, accel, a, b, mid);
    }
    let d = a.dist(b);
    if d < speed.powi(2) / accel { 2. * (d / accel).sqrt() } else { d / speed + speed / accel }
}
/// Fastest drive when the top speed is `mid` times as high between the wings. With `mid` 1 it equals the plain formula.
pub fn slowed(speed: f64, accel: f64, a: V, b: V, mid: f64) -> f64 {
    let d = a.dist(b);
    if d == 0. {
        return 0.;
    }
    // Shares of the way at which a border is crossed.
    let cut = |x: f64| if (a.x < x) != (b.x < x) { ((x - a.x) / (b.x - a.x)).clamp(0., 1.) } else { 0. };
    let (p, q) = (cut(WING), cut(L - WING));
    let at = [0., p.min(q), p.max(q), 1.];
    let len = [0, 1, 2].map(|k| (at[k + 1] - at[k]) * d);
    let top = [0, 1, 2].map(|k| if midfield(a + (b - a) * ((at[k] + at[k + 1]) / 2.)) { speed * mid } else { speed });
    // Speed at each border: no more than either side allows and than can be reached or braked from.
    let mut v = [0., f64::INFINITY, f64::INFINITY, 0.];
    for k in 0..3 {
        if len[k] > 0. {
            v[k] = v[k].min(top[k]);
            v[k + 1] = v[k + 1].min(top[k])
        }
    }
    for k in 0..3 { v[k + 1] = v[k + 1].min((v[k] * v[k] + 2. * accel * len[k]).sqrt()) }
    for k in (0..3).rev() { v[k] = v[k].min((v[k + 1] * v[k + 1] + 2. * accel * len[k]).sqrt()) }
    (0..3).filter(|&k| len[k] > 0.).map(|k| {
        let (u, w) = (v[k], v[k + 1]);
        let peak = top[k].min(((u * u + w * w) / 2. + accel * len[k]).sqrt());
        (2. * peak - u - w) / accel + (len[k] - (2. * peak * peak - u * u - w * w) / (2. * accel)).max(0.) / peak
    }).sum()
}
/// Nearness of the end, from -1 to 1, by tick. Every option asks for it.
pub(crate) fn fade(tick: usize) -> f64 {
    static F: std::sync::LazyLock<Vec<f64>> = std::sync::LazyLock::new(|| (0..=TICKS).map(|k| {
        let rem = (TICKS - k) as f64 * DT;
        2. * sim_core::math::exp(-rem / 12.) - 1.
    }).collect());
    F[tick]
}
const SPOT_P: f64 = 0.18;
/// Speed of a passed note, and the time it needs to come to rest.
pub const PASS_V: f64 = 9.0;
pub const SETTLE: f64 = 0.4;
const PASS_MAX: f64 = 9.0;
pub const DOWN: f64 = 2.0;
/// Generic persistence, identical for every action.
pub const STICK: f64 = 0.15;

pub const START: usize = 0;
pub const PICK: usize = 1;
pub const SOURCE: usize = 2;
pub const NEAR_: usize = 3;
pub const FAR_: usize = 4;
pub const AMP_: usize = 5;
pub const PASS: usize = 6;
pub const DEFEND: usize = 7;
pub const BLOCK: usize = 8;
pub const CLIMB: usize = 9;
pub const TRAP: usize = 10;
pub const WAIT: usize = 11;
pub const PARK: usize = 12;
pub const BUTTON: usize = 13;
pub const HOLD: usize = 14;
pub const SPOT: usize = 15;
pub const ACTIONS: usize = 16;
/// Go to one of the pass landings and be ready there. Offered to the joint coach only.
pub const MEET: usize = 16;
pub const KINDS: usize = 17;
/// Orders of programs only (`program.rs`): drive to a place, and stay at one that may move.
pub const GO: usize = 17;
pub const STAY: usize = 18;
pub const ALL: usize = 19;
pub const FEATURES: usize = 22;
pub const NAMES: [&str; ALL] = [
    "start", "pick", "source", "near", "far", "amp", "pass", "defend", "block", "climb", "trap",
    "wait", "park", "button", "hold", "spotlight", "meet", "go", "stay",
];
pub const CATS: usize = 12;
pub const CAT: [&str; CATS] = [
    "leave", "auto speaker", "auto amp", "amp", "speaker", "amplified", "park", "onstage",
    "spotlit", "harmony", "trap", "fouls won",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    Unused,
    Floor(V),
    Held(usize),
    Shot { side: usize, t: f64, good: bool, auto: bool, amped: bool, from: V },
    /// `to` is where it will come to rest and stays hidden until then. `aim` is where the passer said it would.
    Pass { t: f64, to: V, aim: V },
    Scored,
    Lost,
}
#[derive(Clone, Copy, Debug)]
pub struct Cand {
    /// Robot whose facts fill the inputs (the armed one for the amplify button).
    pub by: usize,
    pub act: usize,
    pub target: usize,
    /// Working spot and, for a pass, the landing (absolute coordinates).
    pub p: V,
    pub aux: V,
    pub prob: f64,
    pub time: f64,
    pub x: [f64; FEATURES],
}
#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub act: usize,
    pub target: usize,
    pub p: V,
    pub aux: V,
    pub prob: f64,
    /// Seconds of handling left once working.
    pub left: f64,
    pub working: bool,
    pub since: f64,
}
#[derive(Clone)]
pub struct Bot {
    pub b: Body,
    pub s: Spec,
    /// The same robot without its hidden form in this match. Read only by the learned coach.
    pub rated: Spec,
    pub side: usize,
    pub note: Option<usize>,
    pub job: Option<Job>,
    pub last: usize,
    pub stage: Option<(usize, usize)>,
    pub down: f64,
    pub left_zone: bool,
    pub touched: bool,
    decide: f64,
    luck: Random,
    tie: Random,
    route: Route,
    routed: f64,
    still: u32,
    blocked: ((usize, usize), f64),
}
/// One thrown pass, for reports only.
#[derive(Clone, Copy, Debug)]
pub struct Pass {
    pub by: usize,
    pub note: usize,
    /// Place in `LANDINGS`, and that point on the field.
    pub spot: usize,
    pub aim: V,
    pub from: V,
    /// Where it came to rest, once it has.
    pub landed: Option<V>,
    /// Who picked it up.
    pub got: Option<usize>,
}
#[derive(Clone, Default)]
pub struct Stats {
    pub points: [[f64; CATS]; 2],
    pub chosen: [[u32; ALL]; 2],
    pub done: [[u32; ALL]; 2],
    pub hit: [[u32; ALL]; 2],
    /// Jobs replaced by another one before they were done.
    pub cut: [[u32; ALL]; 2],
    pub ticks: [[u32; ALL + 1]; 2],
    /// Seconds without movement, handling, waiting or defending.
    pub idle: [f64; 2],
    pub longest: f64,
    pub partner: [u32; 2],
    pub opponent: [u32; 2],
    pub fouls: [[u32; 8]; 2],
    pub windows: [[u32; 2]; 2],
    pub theft: [u32; 2],
    pub passes_got: [u32; 2],
    /// Passed notes picked up by a teammate of the passer, not by the passer.
    pub relays: [u32; 2],
    // The rest is for reports only. By robot: notes brought to the amp and scored there.
    pub amp: [[u32; 2]; 6],
    /// By robot: climbs ordered from the ground, tried to the end, and successful. A climb for a trap counts too.
    pub climb: [[u32; 3]; 6],
    /// By robot: traps tried once up, and scored.
    pub trap: [[u32; 2]; 6],
    pub pass_orders: [[u32; LANDINGS.len()]; 2],
    pub passes: Vec<Pass>,
    /// By robot, for describing behaviour: see `program::BEHAVIOUR`.
    pub behaviour: [[f64; program::MEASURES]; 6],
}
pub const FOUL: [&str; 8] = ["auto line", "source/amp", "podium", "stage", "pin", "closed source or amp", "long throw", "long throw in auto"];

pub struct World<'a> {
    pub tick: usize,
    pub bots: Vec<Bot>,
    pub notes: Vec<Note>,
    pub passer: Vec<Option<usize>>,
    pub supply: [usize; 2],
    feed: [f64; 2],
    pub bank: [u32; 2],
    pub amp_end: [f64; 2],
    pub amp_left: [u32; 2],
    pub traps: [[bool; 3]; 2],
    pub lit: [[bool; 3]; 2],
    pub high: [u32; 2],
    throw: [Option<(f64, usize)>; 2],
    human: [Random; 2],
    /// Tie draws of the joint coach and its next look at the human player's controls.
    lots: [Random; 2],
    consult: [f64; 2],
    pub stats: Stats,
    contact: [[f64; 6]; 6],
    pub(crate) pin: [[(f64, f64, V); 6]; 6],
    pub pressure: Pressure,
    pub press: pressure::State,
    /// Mean roll and bounce of passed notes in metres, and their draws.
    pub landing: [f64; 2],
    floor: Random,
    guard: [f64; 2],
    guard_amp: [f64; 2],
    seen: [(f64, f64, f64); 2],
    control: [&'a Control; 2],
    run: [program::Crew; 2],
    /// Leave out the lost-time report of `pressure.rs`, which changes nothing in play.
    pub quiet: bool,
    pub trace: Option<Vec<(f64, usize, String)>>,
}
fn c1(x: f64) -> f64 {
    x.clamp(-1., 1.)
}
impl Bot {
    /// Ticks without movement while it should drive.
    pub fn still(&self) -> u32 {
        self.still
    }
}
impl<'a> World<'a> {
    pub fn new(specs: [&Spec; 6], control: [&'a Control; 2], seed: u32, trace: bool) -> Self {
        let rng = |k: u32| Random(seed.wrapping_mul(0x9e37_79b1).wrapping_add(k * 0x1000_193));
        let mut form = rng(90);
        let bots = (0..6)
            .map(|i| {
                let mut s = specs[i].clone();
                // Driver and robot form for the whole match.
                let k = 1. + 0.12 * (form.draw() + form.draw() - 1.);
                let f = physics();
                s.range += f.range;
                s.scatter *= f.scatter;
                s.aim *= f.aim;
                if f.all_amp && s.amp.1 == 0. { s.amp = crate::ADDED_AMP }
                s.accel *= f.accel;
                s.source *= f.source;
                s.amp.0 *= f.amp_time;
                s.climb.0 *= f.climb_time;
                if f.floor != 0. { s.floor.1 = (s.floor.1 + f.floor).clamp(0.05, 0.99) }
                if f.trap != 0. && s.trap > 0. { s.trap = (s.trap + f.trap).clamp(0., 1.) }
                let mut rated = s.clone();
                rated.speed *= f.speed;
                s.speed *= k * f.speed;
                s.aim /= k;
                s.source /= k;
                let side = i / 3;
                let p = own(side, STARTS[i % 3]);
                Bot {
                    b: Body { p, r: R, speed: s.speed, accel: s.accel, side, ..Default::default() },
                    s, rated, side, note: Some(i), job: None, last: START, stage: None, down: 0.,
                    left_zone: false, touched: false, decide: 0., luck: rng(1 + i as u32),
                    tie: rng(11 + i as u32), route: Route::default(), routed: -9., still: 0, blocked: ((99, 0), 0.),
                }
            })
            .collect();
        let mut notes: Vec<Note> = (0..6).map(Note::Held).collect();
        for side in 0..2 {
            for y in [4.105, 5.555, 7.005] {
                notes.push(Note::Floor(own(side, v(2.90, y))))
            }
        }
        for k in 0..5 {
            notes.push(Note::Floor(v(L / 2., 4.105 + 1.68 * (k as f64 - 2.))))
        }
        let mut w = World {
            tick: 0, bots, passer: vec![None; notes.len()], notes, supply: [45; 2], feed: [0.; 2],
            bank: [0; 2], amp_end: [-9.; 2], amp_left: [0; 2], traps: [[false; 3]; 2],
            lit: [[false; 3]; 2], high: [3; 2], throw: [None; 2], human: [rng(21), rng(22)],
            lots: [rng(31), rng(32)], consult: [0.; 2],
            stats: Stats::default(), contact: [[-9.; 6]; 6], pin: [[(0., 0., V::ZERO); 6]; 6],
            guard: [0.; 2], guard_amp: [0.; 2], seen: [(0., 0., 0.); 2], control, run: Default::default(), quiet: false,
            landing: [physics().roll, physics().bounce], floor: rng(51), pressure: physics().pressure, press: pressure::State::new(rng), trace: trace.then(Vec::new),
        };
        w.look();
        w.place();
        w
    }
    /// Each robot picks a legal start in turn, seeing its partners' places.
    fn place(&mut self) {
        let plans = [0, 1].map(|side| self.joint(side).then(|| {
            let team: Vec<Actor> = (side * 3..side * 3 + 3).map(|i| Actor {
                who: Who::Robot(i),
                now: false,
                options: (0..4).map(|k| self.cand(i, START, k, own(side, STARTS[k]), V::ZERO, 1., 0.)).collect(),
            }).collect();
            self.solve(side, team)
        }));
        for side in 0..2 {
            if self.programmed(side) {
                self.muster(side);
                continue;
            }
            if let Some(plan) = &plans[side] {
                for (who, k) in plan {
                    let &Who::Robot(i) = who else { unreachable!() };
                    self.stats.chosen[side][START] += 1;
                    self.bots[i].b.p = k.p
                }
                continue;
            }
            let mut taken = [false; 4];
            for i in side * 3..side * 3 + 3 {
                let c: Vec<Cand> = (0..4)
                    .filter(|&k| !taken[k])
                    .map(|k| self.cand(i, START, k, own(side, STARTS[k]), V::ZERO, 1., 0.))
                    .collect();
                let n = self.choose(i, &c, None);
                taken[c[n].target] = true;
                self.stats.chosen[side][START] += 1;
                self.bots[i].b.p = c[n].p;
            }
        }
    }
    /// Loose notes in the own wing and neutral space, and the score difference, once per tick.
    fn look(&mut self) {
        let s = self.score();
        for side in 0..2 {
            let (mut wing, mut mid) = (0., 0.);
            for n in &self.notes {
                if let Note::Floor(a) = n {
                    let x = own(side, *a).x;
                    if x < WING { wing += 1. } else if x < L - WING { mid += 1. }
                }
            }
            self.seen[side] = (wing, mid, ((s[side] - s[1 - side]) / 20.).tanh());
        }
    }
    /// Loose notes in the own wing and in neutral space, and the score difference from -1 to 1.
    pub fn seen(&self, side: usize) -> (f64, f64, f64) {
        self.seen[side]
    }
    pub fn t(&self) -> f64 {
        self.tick as f64 * DT
    }
    pub fn auto(&self) -> bool {
        self.tick < AUTO
    }
    /// Seconds to the final buzzer.
    pub fn rem(&self) -> f64 {
        (TICKS - self.tick) as f64 * DT
    }
    pub fn score(&self) -> [f64; 2] {
        self.stats.points.map(|p| p.iter().sum())
    }
    pub fn amplified(&self, side: usize, at: f64) -> bool {
        self.amp_left[side] > 0 && at < self.amp_end[side]
    }
    fn say(&mut self, i: usize, s: impl FnOnce() -> String) {
        let t = self.t();
        if let Some(l) = &mut self.trace {
            l.push((t, i, s()))
        }
    }
    fn award(&mut self, side: usize, cat: usize, n: f64) {
        self.stats.points[side][cat] += n
    }
    pub fn shot_p(&self, i: usize, p: V) -> f64 {
        let b = &self.bots[i];
        let q = own(b.side, p);
        let d = q.dist(SPEAKER);
        let across = ((q.y - SPEAKER.y).abs() / d).min(1.);
        let angle = 1. - 0.35 * across.powi(3);
        let mut k = b.s.near * angle / (1. + sim_core::math::exp((d - b.s.range) / 0.55));
        // The core of the stage stands in the way of a rising shot.
        if line_hits(q, SPEAKER, CORE, 0.45) && q.x > CORE.x {
            k *= 0.2
        }
        for (j, o) in self.bots.iter().enumerate() {
            if o.side != b.side && o.b.p.dist(p) < physics().shade_reach && line_hits(p, own(b.side, SPEAKER), o.b.p, 0.4) {
                k *= if physics().blocker && j % 3 == 2 { 0. } else { physics().shade[!o.s.tall as usize] }
            }
        }
        k
    }
    pub fn travel(&self, i: usize, p: V) -> f64 {
        let b = &self.bots[i];
        ride(b.s.speed, b.s.accel, b.b.p, p)
    }
    /// G404 and G414: may this robot make a note enter its own WING from here?
    pub fn may_enter_wing(&self, side: usize, p: V) -> bool {
        let x = own(side, p).x;
        if self.auto() { x - R < WING } else { x + R < L - WING }
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cand(&self, i: usize, act: usize, target: usize, p: V, aux: V, prob: f64, work: f64) -> Cand {
        let me = &self.bots[i];
        let side = me.side;
        let go = self.travel(i, p) + if me.stage.is_some() && act != CLIMB { DOWN } else { 0. };
        let place = if act == PASS { aux } else { p };
        let q = own(side, place);
        let rem = self.rem();
        let arrive = self.t() + go;
        let (mut same, mut mate, mut held, mut foe) = (0., 9f64, 0., 9f64);
        for (j, o) in self.bots.iter().enumerate() {
            let d = o.b.p.dist(place);
            if o.side != side {
                foe = foe.min(d)
            } else if j != i {
                mate = mate.min(d);
                held += o.note.is_some() as u8 as f64;
                same += o.job.is_some_and(|k| k.act == act && k.p.dist(p) < 0.8) as u8 as f64;
            }
        }
        let (wing, mid, lead) = self.seen[side];
        let up = |chain: usize| {
            self.bots.iter().enumerate().filter(|(j, o)| {
                *j != i && o.side == side
                    && (o.stage.is_some_and(|s| s.0 == chain)
                        || o.job.is_some_and(|k| (k.act == CLIMB || k.act == TRAP) && k.target / 2 == chain))
            }).count() as f64
        };
        let window = if self.amplified(side, arrive) {
            (self.amp_end[side] - arrive) / 10. * 2. - 1.
        } else { -1. };
        let x = [
            go / 2.5 - 1.,
            prob * 2. - 1.,
            q.x / (L / 2.) - 1.,
            q.y / (W / 2.) - 1.,
            if me.note.is_some() { 1. } else { -1. },
            if self.auto() { 1. } else { -1. },
            rem / 76.5 - 1.,
            fade(self.tick),
            self.bank[side] as f64 - 1.,
            window,
            same - 1.,
            foe / 4. - 1.,
            held - 1.,
            wing / 2. - 1.,
            lead,
            if me.last == act { 1. } else { -1. },
            (me.s.range - 4.2) / 1.4,
            if me.s.amp.1 > 0. { (1.1 - me.s.amp.0) * 2. } else { -1. },
            (me.s.speed - 4.15) / 0.55,
            mate / 4. - 1.,
            own(side, me.b.p).x / (L / 2.) - 1.,
            if act == CLIMB || act == TRAP { up(target / 2) - 1. } else { mid / 2. - 1. },
        ].map(c1);
        Cand { by: i, act, target, p, aux, prob, time: go + work, x }
    }
    /// Every feasible (action, target) pair for one robot.
    pub fn options(&self, i: usize) -> Vec<Cand> {
        self.list(i, false)
    }
    /// The same list, and with `ahead` also places to await a pass and own passes still in the air.
    pub fn list(&self, i: usize, ahead: bool) -> Vec<Cand> {
        let me = &self.bots[i];
        let (side, s) = (me.side, &me.s);
        let tele = !self.auto();
        let map = &maps()[s.tall as usize].field;
        let mut out = Vec::with_capacity(40);
        let mut add = |a, k, p, aux, prob, w| {
            // A way that just proved blocked is left out for two seconds.
            if !(me.blocked.0 == (a, k) && self.t() < me.blocked.1) {
                out.push(self.cand(i, a, k, p, aux, prob, w))
            }
        };
        // Coming to rest here.
        let here = fit(map, me.b.p + me.b.vel * (me.b.vel.len() / (2. * s.accel)));
        if let Some((chain, lane)) = me.stage {
            add(CLIMB, chain * 2 + lane, me.b.p, V::ZERO, 1., 0.);
        }
        if me.note.is_some() {
            for (k, &p) in NEAR.iter().enumerate() {
                let p = own(side, p);
                add(NEAR_, k, p, V::ZERO, self.shot_p(i, p), s.aim);
            }
            for k in 0..FAR.len() + 1 {
                let p = if k < FAR.len() { own(side, FAR[k]) } else { here };
                if !self.may_enter_wing(side, p) {
                    continue;
                }
                let q = self.shot_p(i, p);
                // Under one in fifty is out of reach for this shooter.
                if q > 0.02 {
                    add(FAR_, k, p, V::ZERO, q, s.aim)
                }
            }
            if s.amp.1 > 0. {
                add(AMP_, 0, own(side, AMP), V::ZERO, s.amp.1, s.amp.0)
            }
            for (k, &l) in LANDINGS.iter().enumerate() {
                let to = own(side, l);
                let mut from = here;
                if from.dist(to) > physics().pass_max {
                    from = to + (from - to).unit() * physics().pass_max
                }
                if l.x < WING && !self.may_enter_wing(side, from) {
                    let edge = if tele { L - WING - R - 0.1 } else { WING + R - 0.1 };
                    from = v(own(side, v(edge, 0.)).x, from.y);
                }
                from = fit(map, from);
                if from.dist(to) > 1.5 && from.dist(to) <= physics().pass_max + 0.3
                    && (l.x >= WING || self.may_enter_wing(side, from)) {
                    add(PASS, k, from, to, 1., s.aim + physics().throw)
                }
            }
        } else {
            for (k, n) in self.notes.iter().enumerate() {
                if let Note::Floor(a) = *n {
                    // G405: hands off notes in the far wing during AUTO.
                    if !tele && own(side, a).x > L - WING {
                        continue;
                    }
                    let p = fit(map, a);
                    if p.dist(a) < R + 0.15 {
                        add(PICK, k, p, a, s.floor.1, s.floor.0)
                    }
                }
            }
            if tele && self.supply[side] > 0 && physics().ground < 0. {
                for k in 0..2 {
                    add(SOURCE, k, own(side, source_lane(k)), V::ZERO, 0.97, s.source)
                }
            }
        }
        if tele {
            for j in (1 - side) * 3..(1 - side) * 3 + 3 {
                let o = &self.bots[j];
                // Safety: let go of a pin before the count of five.
                if self.pressure.on {
                    // The defender lets go of a pin by itself. `aux` tells whether it can get in the way.
                    if o.stage.is_none() {
                        let (p, hit) = self.intercept(i, j, false);
                        add(DEFEND, j % 3, fit(map, p), v(hit as u8 as f64, 0.), self.view(j).note as u8 as f64, 0.)
                    }
                } else if o.stage.is_none() && self.pin[i][j].0 < 4. {
                    let lead = o.b.p + o.b.vel * 0.4;
                    add(DEFEND, j % 3, map.clamp(lead, R), V::ZERO, o.note.is_some() as u8 as f64, 0.)
                }
            }
            for (k, &p) in BLOCKS.iter().enumerate() {
                add(BLOCK, k, own(side, p), V::ZERO, 1., 0.)
            }
            if me.stage.is_none() {
                for k in 0..6 {
                    let p = own(side, climb_place(k / 2, k % 2));
                    let full = self.bots.iter().any(|o| o.side == side && o.stage == Some((k / 2, k % 2)));
                    if full {
                        continue;
                    }
                    let shared = self.bots.iter().any(|o| o.side == side && o.stage.is_some_and(|x| x.0 == k / 2));
                    let q = s.climb.1 * if shared { 0.88 } else { 1. };
                    add(CLIMB, k, p, V::ZERO, q, s.climb.0);
                    if me.note.is_some() && s.trap > 0. && !self.traps[side][k / 2] {
                        add(TRAP, k, p, V::ZERO, q * s.trap, trap_left(s.climb.0))
                    }
                }
            }
            let mut p = own(side, me.b.p);
            if !on_stage_zone(p) {
                let to = CORE - p;
                for _ in 0..80 {
                    if on_stage_zone(p) { break }
                    p = p + to.unit() * 0.1;
                }
            }
            add(PARK, 0, fit(map, own(side, p)), V::ZERO, 1., 0.);
            for k in 0..3 {
                let q = (climb_place(k, 0) + climb_place(k, 1)) * 0.5;
                add(PARK, k + 1, own(side, q), V::ZERO, 1., 0.)
            }
        }
        add(WAIT, 0, here, V::ZERO, 1., 0.);
        for (k, &p) in WAITS.iter().enumerate() {
            add(WAIT, k + 1, own(side, p), V::ZERO, 1., 0.)
        }
        if ahead && me.note.is_none() {
            for (k, &p) in LANDINGS.iter().enumerate() {
                add(MEET, k, fit(map, own(side, p)), V::ZERO, 1., 0.)
            }
            for (k, n) in self.notes.iter().enumerate() {
                // The passer told its own team where the note should land. Opponents see it once it lies there.
                if let Note::Pass { aim, .. } = *n && self.passer[k].is_some_and(|j| j / 3 == side) {
                    if !tele && own(side, aim).x > L - WING {
                        continue;
                    }
                    let p = fit(map, aim);
                    if p.dist(aim) < R + 0.15 {
                        add(PICK, k, p, aim, s.floor.1, s.floor.0)
                    }
                }
            }
        }
        out
    }
    fn choose(&mut self, i: usize, c: &[Cand], now: Option<(usize, usize)>) -> usize {
        let side = self.bots[i].side;
        let control = self.control[side];
        let mut best = (f64::NEG_INFINITY, 0);
        for (n, k) in c.iter().enumerate() {
            let mut s = control.value(self, i, k);
            if now == Some((k.act, k.target)) {
                s += control.stick()
            }
            s += self.bots[i].tie.draw() * control.tie();
            if s > best.0 {
                best = (s, n)
            }
        }
        best.1
    }
    fn decide(&mut self, i: usize) {
        let c = self.options(i);
        let old = self.bots[i].job;
        let now = old.map(|j| (j.act, j.target));
        let n = self.choose(i, &c, now);
        self.dispatch(i, c[n])
    }
    fn dispatch(&mut self, i: usize, k: Cand) {
        let old = self.bots[i].job;
        let now = old.map(|j| (j.act, j.target));
        let t = self.t();
        self.bots[i].decide = t + 0.5;
        if now == Some((k.act, k.target)) {
            let j = self.bots[i].job.as_mut().unwrap();
            // "Here" and moving targets are refreshed.
            if !(k.act == FAR_ && k.target == FAR.len() || k.act == WAIT && k.target == 0) {
                j.p = k.p;
            }
            j.aux = k.aux;
            return;
        }
        let side = self.bots[i].side;
        self.stats.chosen[side][k.act] += 1;
        if k.act == PASS && k.target < LANDINGS.len() { self.stats.pass_orders[side][k.target] += 1 }
        if matches!(k.act, CLIMB | TRAP) && self.bots[i].stage.is_none() { self.stats.climb[i][0] += 1 }
        if let Some(j) = old {
            self.stats.cut[side][j.act] += 1
        }
        let s = &self.bots[i].s;
        let left = match k.act {
            PICK => s.floor.0,
            SOURCE => s.source,
            NEAR_ | FAR_ => s.aim,
            PASS => s.aim + physics().throw,
            AMP_ => s.amp.0,
            CLIMB => if self.bots[i].stage.is_some() { 0. } else { s.climb.0 },
            TRAP => trap_left(s.climb.0),
            WAIT | MEET => 1.5,
            _ => 0.,
        };
        let b = &mut self.bots[i];
        if b.stage.is_some() && k.act != CLIMB {
            b.stage = None;
            b.down = DOWN;
        }
        b.job = Some(Job { act: k.act, target: k.target, p: k.p, aux: k.aux, prob: k.prob, left, working: false, since: t });
        b.routed = -9.;
        self.say(i, || format!("{} {} p={:.2} eta={:.1}", NAMES[k.act], k.target, k.prob, k.time));
    }
    fn finish(&mut self, i: usize, ok: bool) {
        let b = &mut self.bots[i];
        if let Some(j) = b.job.take() {
            b.last = j.act;
            b.decide = 0.;
            self.stats.done[b.side][j.act] += 1;
            self.stats.hit[b.side][j.act] += ok as u32;
            self.say(i, || format!("  {} {}", NAMES[j.act], if ok { "ok" } else { "failed" }));
        }
    }
    fn humans(&mut self, side: usize) {
        let base = side * 3;
        if self.auto() || self.tick >= TICKS {
            return;
        }
        // Controllers without a rule of their own for the source keep three notes lying there.
        if physics().ground >= 0. && !self.programmed(side) { self.stock(side, 3, true) }
        if self.programmed(side) {
            return self.program_humans(side);
        }
        if self.joint(side) {
            // The team decision works the controls. A note already thrown still arrives here.
            if self.rem() <= 20. { self.thrown(side) }
            return;
        }
        if let Some(c) = self.button(side) {
            let n = self.choose(base, &c, None);
            if c[n].act == BUTTON {
                self.press(side)
            }
        }
        if self.rem() <= 20. {
            if self.throw[side].is_some() {
                self.thrown(side)
            } else {
                let c = self.spots(side);
                if !c.is_empty() {
                    let n = self.choose(base, &c, None);
                    self.toss(side, c[n].target / 2)
                }
            }
        }
    }
    /// Amplify or hold, when the button is live.
    fn button(&self, side: usize) -> Option<Vec<Cand>> {
        let base = side * 3;
        if self.auto() || self.bank[side] < 2 || self.amplified(side, self.t()) {
            return None;
        }
        let near = self.bots[base..base + 3].iter().filter(|b| b.note.is_some() && own(side, b.b.p).x < WING).count();
        // Judged at the speaker: the closest armed robot stands in for the human's view.
        let armed = (base..base + 3).filter(|&j| self.bots[j].note.is_some())
            .min_by(|&a, &b| self.bots[a].b.p.dist(own(side, SPEAKER)).total_cmp(&self.bots[b].b.p.dist(own(side, SPEAKER))))
            .unwrap_or(base);
        Some([BUTTON, HOLD].iter()
            .map(|&a| self.cand(armed, a, 0, own(side, NEAR[0]), V::ZERO, near as f64 / 3., 0.)).collect())
    }
    /// The note at the own source that lies nearest to where they land, unless `taken`.
    fn lying(&self, side: usize, taken: impl Fn(usize) -> bool) -> Option<(usize, V)> {
        let at = own(side, CHUTE);
        self.notes.iter().enumerate().filter_map(|(k, n)| match n { Note::Floor(a) if a.dist(at) < 1.5 && !taken(k) => Some((k, *a)), _ => None })
            .min_by(|a, b| a.1.dist(at).total_cmp(&b.1.dist(at)))
    }
    /// The human player throws one note to the floor if fewer than `keep` lie at the source that no partner is already taking.
    /// People time the throw: for a robot on its way they wait until it gets there before any opponent could, or until it is right
    /// there. `early` leaves notes lying with no robot near, as long as no opponent is within 5 m.
    fn stock(&mut self, side: usize, keep: usize, early: bool) {
        let t = self.t();
        let at = own(side, CHUTE);
        if self.supply[side] == 0 || t < self.feed[side] { return }
        let team = side * 3..side * 3 + 3;
        let free = self.notes.iter().enumerate().filter(|(k, n)| matches!(n, Note::Floor(p) if p.dist(at) < 1.5)
            && !team.clone().any(|j| self.bots[j].job.is_some_and(|q| q.act == PICK && q.target == *k))).count();
        if free >= keep { return }
        let near = |it: std::ops::Range<usize>, empty: bool| it.filter(|&j| !empty || self.bots[j].note.is_none()).map(|j| self.bots[j].b.p.dist(at)).fold(99., f64::min);
        let (foe, mine) = (near((1 - side) * 3..(1 - side) * 3 + 3, false), near(team, true));
        // Their way at full speed against its way at a careful one.
        if !(early && foe > 5. || mine < 1. || foe / 4.5 > mine / CREEP + 0.2) { return }
        self.feed[side] = t + physics().feed;
        self.supply[side] -= 1;
        let r = &mut self.human[side];
        let p = at + v(r.draw() - 0.5, r.draw() - 0.5) * 0.6;
        self.passer.push(None);
        self.notes.push(Note::Floor(p));
        self.say(side * 3, || "** note thrown in at the source".into());
    }
    fn press(&mut self, side: usize) {
        self.stats.chosen[side][BUTTON] += 1;
        self.stats.windows[side][0] += 1;
        self.bank[side] = 0;
        self.amp_end[side] = self.t() + 10.;
        self.amp_left[side] = 4;
        self.say(side * 3, || "** AMPLIFY".into());
    }
    fn thrown(&mut self, side: usize) {
        if let Some((at, k)) = self.throw[side] && self.t() >= at {
            if self.human[side].draw() < SPOT_P {
                self.lit[side][k] = true;
            }
            self.throw[side] = None;
        }
    }
    /// Chains a high note can be thrown at now.
    fn spots(&self, side: usize) -> Vec<Cand> {
        let base = side * 3;
        if self.auto() || self.rem() > 20. || self.throw[side].is_some() || self.high[side] == 0 {
            return vec![];
        }
        (0..3).filter(|&k| !self.lit[side][k])
            .map(|k| self.cand(base, SPOT, k * 2, own(side, climb_place(k, 0)), V::ZERO,
                self.bots[base..base + 3].iter().filter(|b| b.stage.is_some_and(|s| s.0 == k)).count() as f64 / 3., 0.))
            .collect()
    }
    fn toss(&mut self, side: usize, chain: usize) {
        self.stats.chosen[side][SPOT] += 1;
        self.high[side] -= 1;
        self.throw[side] = Some((self.t() + 2., chain));
    }
    fn joint(&self, side: usize) -> bool {
        self.control[side].joint().is_some()
    }
    /// May this robot be given another job now?
    fn open(&self, i: usize) -> bool {
        let b = &self.bots[i];
        b.down <= 0. && b.job.is_none_or(|j| !j.working || b.stage.is_some() || matches!(j.act, WAIT | MEET | PARK | BLOCK | DEFEND | GO | STAY))
    }
    /// Everyone the coach directs, with what each can do. A robot that cannot be interrupted keeps its job as its
    /// only option, so the others still see it.
    pub fn actors(&self, side: usize) -> Vec<Actor> {
        let mut team = vec![];
        for i in side * 3..side * 3 + 3 {
            let job = self.bots[i].job;
            if self.open(i) {
                let mut options = self.list(i, true);
                let at = job.and_then(|j| options.iter().position(|c| (c.act, c.target) == (j.act, j.target)));
                if let Some(at) = at { options.swap(0, at) }
                team.push(Actor { who: Who::Robot(i), now: at.is_some(), options })
            } else if let Some(j) = job {
                let c = self.cand(i, j.act, j.target, j.p, j.aux, j.prob, j.left);
                team.push(Actor { who: Who::Robot(i), now: true, options: vec![c] })
            }
        }
        if let Some(options) = self.button(side) {
            team.push(Actor { who: Who::Button, now: false, options })
        }
        let options = self.spots(side);
        if !options.is_empty() {
            team.push(Actor { who: Who::Spot, now: false, options })
        }
        team
    }
    fn solve(&mut self, side: usize, mut team: Vec<Actor>) -> Vec<(Who, Cand)> {
        let mut lots = self.lots[side].clone();
        for a in &mut team {
            // The selector always keeps the first option. Without a present job that is a random one.
            if !a.now {
                let n = lots.index(a.options.len());
                a.options.swap(0, n)
            }
        }
        let policy = self.control[side].joint().unwrap();
        let limit = if let Control::Listed(_, n) = self.control[side] { *n } else { joint::LIMIT };
        let n = joint::search(self, side, &team, policy, &mut lots, limit).0;
        self.lots[side] = lots;
        team.iter().zip(n).map(|(a, n)| (a.who, a.options[n])).collect()
    }
    /// One decision for the whole alliance, if a robot needs a job or the human player has a control to work.
    fn propose(&mut self, side: usize) -> Option<Vec<(Who, Cand)>> {
        let t = self.t();
        let due = (side * 3..side * 3 + 3).any(|i| self.open(i) && (self.bots[i].job.is_none() || t >= self.bots[i].decide));
        let human = t >= self.consult[side] && (self.button(side).is_some() || !self.spots(side).is_empty());
        if !due && !human {
            return None;
        }
        self.consult[side] = t + 0.25;
        let team = self.actors(side);
        Some(self.solve(side, team))
    }
    fn carry_out(&mut self, side: usize, plan: Vec<(Who, Cand)>) {
        for (who, k) in plan {
            match who {
                Who::Robot(i) => if self.open(i) { self.dispatch(i, k) },
                Who::Button => if k.act == BUTTON { self.press(side) },
                Who::Spot => self.toss(side, k.target / 2),
            }
        }
    }
    fn act(&mut self, i: usize) {
        let t = self.t();
        let Some(mut j) = self.bots[i].job else { return };
        let side = self.bots[i].side;
        // Still on its way down from the chain.
        if self.programmed(side) && self.bots[i].down > 0. { return }
        let p = self.bots[i].b.p;
        // The note went away.
        let mut airborne = false;
        if j.act == PICK {
            match self.notes[j.target] {
                Note::Floor(a) => {
                    // A pass came to rest beside its aim. Only the joint coach sends robots there early.
                    if j.aux != a && self.ahead(side) {
                        j.p = fit(&maps()[self.bots[i].s.tall as usize].field, a);
                        self.bots[i].routed = -9.;
                        if j.p.dist(a) >= R + 0.15 {
                            return self.finish(i, false);
                        }
                    }
                    j.aux = a
                }
                Note::Pass { .. } if self.ahead(side) => airborne = true,
                _ => return self.finish(i, false),
            }
        }
        if j.act == SOURCE && physics().ground >= 0. {
            // The order is to collect at the source: the first free note that lies there is the one.
            // A partner that waits nearer to it goes first.
            let at = own(side, CHUTE);
            let d = p.dist(at);
            let first = d < 4. && !(side * 3..side * 3 + 3).any(|o| o != i && self.bots[o].job.is_some_and(|q| q.act == SOURCE) && self.bots[o].b.p.dist(at) < d);
            match self.lying(side, |k| (side * 3..side * 3 + 3).any(|o| o != i && self.bots[o].job.is_some_and(|q| q.act == PICK && q.target == k))).filter(|_| first) {
                Some((k, a)) => {
                    let b = &mut self.bots[i];
                    let p = fit(&maps()[b.s.tall as usize].field, a);
                    j = Job { act: PICK, target: k, p, aux: a, prob: b.s.floor.1, left: b.s.floor.0, ..j };
                    b.routed = -9.;
                    b.job = Some(j)
                }
                None if self.supply[side] == 0 && self.lying(side, |_| false).is_none() => return self.finish(i, false),
                None => return,
            }
        }
        if j.act == SOURCE && self.supply[side] == 0 {
            return self.finish(i, false);
        }
        let there = if j.act == PICK {
            !airborne && p.dist(j.aux) < R + 0.17
        } else if j.act == PARK {
            on_stage_zone(own(side, p))
        } else {
            p.dist(j.p) < 0.18 && self.bots[i].b.vel.len() < 0.5
        };
        if !j.working {
            j.working = there;
        } else if !there && j.act != PICK && p.dist(j.p) > 0.35 {
            j.working = false; // pushed off the spot
        }
        if matches!(j.act, DEFEND | BLOCK) {
            if t - j.since > 4. && !(self.pressure.on && j.act == DEFEND) {
                return self.finish(i, true);
            }
        } else if j.act == PARK {
            if j.working && t - j.since > 2. {
                return self.finish(i, true);
            }
        } else if j.act == STAY {
        } else if j.act == WAIT || j.working && !(self.bots[i].touched && j.act != WAIT) {
            j.left -= DT
        }
        self.bots[i].job = Some(j);
        if j.left > 0. || !(j.working || j.act == WAIT) || matches!(j.act, DEFEND | BLOCK | PARK | STAY) {
            return;
        }
        let u = self.bots[i].luck.draw();
        let auto = self.auto();
        match j.act {
            WAIT | MEET | GO => self.finish(i, true),
            PICK => {
                let ok = u < j.prob;
                if ok {
                    if let Some(from) = self.passer[j.target].take() {
                        if from / 3 == side {
                            self.stats.passes_got[side] += 1;
                            self.stats.relays[side] += (from != i) as u32;
                            self.stats.behaviour[from][8] += (from != i) as u8 as f64
                        } else {
                            self.stats.theft[side] += 1;
                            self.stats.behaviour[i][11] += 1.
                        }
                        if let Some(p) = self.pass_of(j.target) { p.got = Some(i) }
                    }
                    self.notes[j.target] = Note::Held(i);
                    self.stats.behaviour[i][3] += 1.;
                    self.bots[i].note = Some(j.target);
                }
                self.finish(i, ok)
            }
            SOURCE => {
                if t < self.feed[side] {
                    return;
                }
                self.feed[side] = t + physics().feed;
                self.supply[side] -= 1;
                let ok = u < 0.97;
                let n = self.notes.len();
                self.passer.push(None);
                self.notes.push(if ok { Note::Held(i) } else {
                    Note::Floor(own(side, v(14.7, 1.3)))
                });
                if ok {
                    self.bots[i].note = Some(n);
                    self.stats.behaviour[i][4] += 1.
                }
                self.finish(i, ok)
            }
            NEAR_ | FAR_ => {
                let Some(n) = self.bots[i].note else { return self.finish(i, false) };
                let q = self.shot_p(i, p);
                // Nothing gets past: it keeps the note.
                if q <= 0. { return self.finish(i, false) }
                let at = t + own(side, p).dist(SPEAKER) / 12.;
                self.notes[n] = Note::Shot { side, t: at, good: u < q, auto, amped: self.amplified(side, at), from: p };
                self.bots[i].note = None;
                self.stats.behaviour[i][5] += (u < q) as u8 as f64;
                self.finish(i, u < q)
            }
            AMP_ => {
                let Some(n) = self.bots[i].note else { return self.finish(i, false) };
                let ok = u < j.prob;
                self.stats.amp[i][0] += 1;
                self.stats.amp[i][1] += ok as u32;
                self.stats.behaviour[i][6] += ok as u8 as f64;
                self.bots[i].note = None;
                if ok {
                    self.notes[n] = Note::Scored;
                    self.award(side, if auto { 2 } else { 3 }, if auto { 2. } else { 1. });
                    if !self.amplified(side, t) {
                        self.bank[side] = (self.bank[side] + 1).min(2)
                    }
                } else {
                    self.notes[n] = Note::Floor(own(side, v(1.84 + (u * 37.).fract() - 0.5, 7.6)))
                }
                self.finish(i, ok)
            }
            PASS => {
                let Some(n) = self.bots[i].note else { return self.finish(i, false) };
                let b = &mut self.bots[i];
                let d = p.dist(j.aux);
                let mut g = || (b.luck.draw() + b.luck.draw() + b.luck.draw() - 1.5) * 2.;
                let e = v(g(), g()) * (b.s.scatter * d);
                let to = maps()[0].field.clamp(j.aux + e, 0.2);
                b.note = None;
                self.notes[n] = Note::Pass { t: t + d / PASS_V + SETTLE, to, aim: j.aux };
                self.passer[n] = Some(i);
                self.stats.passes.push(Pass { by: i, note: n, spot: j.target, aim: j.aux, from: p, landed: None, got: None });
                if self.pressure.on { self.launched(n, p, to, d / PASS_V + SETTLE) }
                self.stats.behaviour[i][7] += 1.;
                if self.programmed(side) { self.long_throw(i, p, to) }
                self.finish(i, true)
            }
            CLIMB | TRAP => {
                if self.bots[i].stage.is_some() {
                    // Staying up is a renewed choice every half second.
                    return;
                }
                let place = (j.target / 2, j.target % 2);
                let busy = self.bots.iter().any(|o| o.side == side && o.stage == Some(place));
                let shared = self.bots.iter().any(|o| o.side == side && o.stage.is_some_and(|x| x.0 == place.0));
                let q = self.bots[i].s.climb.1 * if shared { 0.88 } else { 1. };
                let ok = !busy && u < q;
                self.stats.climb[i][1] += 1;
                self.stats.climb[i][2] += ok as u32;
                if ok {
                    self.bots[i].stage = Some(place);
                    if j.act == TRAP {
                        let hit = self.bots[i].luck.draw() < self.bots[i].s.trap && !self.traps[side][place.0];
                        self.stats.trap[i][0] += 1;
                        self.stats.trap[i][1] += hit as u32;
                        if let Some(n) = self.bots[i].note.take() {
                            self.notes[n] = if hit { Note::Scored } else { Note::Floor(self.bots[i].b.p) };
                        }
                        if hit {
                            self.traps[side][place.0] = true;
                            self.award(side, 10, 5.)
                        }
                    }
                }
                self.finish(i, ok)
            }
            _ => {}
        }
    }
    fn drive(&mut self) {
        let t = self.t();
        let mid = physics().mid_slow;
        if mid != 1. {
            // Steering reads the body's top speed, so partners and opponents reckon with it too.
            for b in &mut self.bots { b.b.speed = if midfield(b.b.p) { b.s.speed * mid } else { b.s.speed } }
        }
        let on = self.pressure.on;
        let mut hits = [false; 6];
        if on {
            for i in 0..6 {
                if let Some(j) = self.bots[i].job && j.act == DEFEND {
                    let (p, hit) = self.defend(i, &j);
                    hits[i] = hit;
                    let p = fit(&maps()[self.bots[i].s.tall as usize].field, p);
                    self.bots[i].job.as_mut().unwrap().p = p
                }
            }
        }
        let mut want = [V::ZERO; 6];
        for (i, slot) in want.iter_mut().enumerate() {
            let b = &mut self.bots[i];
            b.b.docked = b.stage.is_some();
            let Some(j) = b.job else { continue };
            if b.stage.is_some() || b.down > 0. {
                continue;
            }
            let map = &maps()[b.s.tall as usize];
            if t - b.routed > if j.act == DEFEND { 0.2 } else { 0.5 } {
                b.routed = t;
                map.graph.route(b.b.p, j.p, &mut b.route);
            }
            let next = b.route.point(&map.graph, b.b.p);
            let d = b.b.p.dist(next) + b.route.remaining();
            let mut speed = if mid != 1. { b.b.speed } else { b.s.speed };
            if j.act != DEFEND || on && !hits[i] {
                // Sweep over floor notes without stopping.
                let stop = if j.act == PICK { d + 0.25 } else { d };
                speed = speed.min((1.5 * b.s.accel * stop).sqrt()).min(d * 6.);
            }
            let ground = physics().ground;
            if ground > 0. && matches!(j.act, PICK | SOURCE) && at_chute(j.p) {
                // `ground` seconds at creeping speed up to the moment the note is in, and brakes before that.
                let zone = R + 0.17 + CREEP * (ground - b.s.floor.0).max(0.);
                speed = speed.min((CREEP * CREEP + 1.5 * b.s.accel * (d - zone).max(0.)).sqrt())
            }
            *slot = (next - b.b.p).unit() * speed;
            b.b.goal = (j.act != DEFEND || on && !hits[i]).then_some(j.p);
        }
        for i in 0..6 {
            self.bots[i].b.want = want[i]
        }
        let base: [Driver; 6] = std::array::from_fn(|i| Driver {
            b: self.bots[i].b,
            fixed: self.bots[i].stage.is_some(),
            ..Default::default()
        });
        for i in 0..6 {
            let b = &self.bots[i];
            if b.stage.is_some() {
                self.bots[i].b.vel = V::ZERO;
                continue;
            }
            let mut d = base;
            for (j, o) in d.iter_mut().enumerate() {
                if j / 3 != i / 3 {
                    // Opponents are judged by what they are visibly doing.
                    o.guessed = true;
                    o.b.want = o.b.vel;
                    o.b.goal = None;
                    if on {
                        let s = self.view(j);
                        (o.b.p, o.b.vel, o.b.want) = (s.p, s.vel, s.vel)
                    }
                }
            }
            if let Some(k) = b.job && k.act == DEFEND && (!on || hits[i]) {
                d[(1 - b.side) * 3 + k.target].ignore = true
            }
            let f = &maps()[b.s.tall as usize].field;
            want[i] = steer_in(i, &d, |p, r| f.clear(p, r), DT * 2., 0.12);
        }
        for i in 0..6 {
            self.bots[i].b.want = want[i]
        }
    }
    fn foul(&mut self, by: usize, kind: usize, n: f64) {
        self.stats.fouls[by / 3][kind] += 1;
        self.award(1 - by / 3, 11, n);
        self.say(by, || format!("!! foul {} {}", FOUL[kind], n));
    }
    fn contacts(&mut self) {
        let t = self.t();
        let rem = self.rem();
        for b in &mut self.bots {
            b.touched = false
        }
        for i in 0..6 {
            for j in i + 1..6 {
                let field = &maps()[(self.bots[i].s.tall && self.bots[j].s.tall) as usize].field;
                let shoved = self.pressure.on && i / 3 != j / 3;
                let pushed = shoved && self.shove(i, j, field);
                let (l, r) = self.bots.split_at_mut(j);
                let (a, b) = (&mut l[i], &mut r[0]);
                let hit = if shoved { pushed } else { field.resolve(&mut a.b, &mut b.b, 0.3).is_some() };
                let close = a.b.p.dist(b.b.p) < 2. * R + 0.03;
                if a.side == b.side {
                    if hit { self.stats.partner[a.side] += 1 }
                    continue;
                }
                if hit || close {
                    if hit { self.stats.opponent[a.side] += 1; self.stats.opponent[b.side] += 1 }
                    a.touched = true;
                    b.touched = true;
                }
                for (o, w) in [(i, j), (j, i)] {
                    self.judge(o, w, hit || close, t, rem);
                }
            }
        }
        for b in &mut self.bots {
            if b.stage.is_none() {
                maps()[b.s.tall as usize].field.contain(&mut b.b)
            }
        }
        // G421: two robots together closing the opposing source.
        for side in 0..2 {
            let n = self.bots.iter().filter(|b| b.side == side
                && b.job.is_some_and(|j| matches!(j.act, BLOCK | DEFEND | GO | STAY))
                && own(1 - side, b.b.p).dist(v(15.3, 1.1)) < 2.5).count();
            // The same at the opposing amp. Only programs can send two robots there.
            let m = if self.programmed(side) { self.bots.iter().filter(|b| b.side == side
                && b.job.is_none_or(|j| matches!(j.act, BLOCK | DEFEND | GO | STAY)) && own(1 - side, b.b.p).dist(AMP) < 2.).count() } else { 0 };
            self.guard_amp[side] = if m >= 2 { self.guard_amp[side] + DT } else { 0. };
            if self.guard_amp[side] >= 5. {
                self.guard_amp[side] = 0.;
                self.foul(side * 3, 5, 5.)
            }
            self.guard[side] = if n >= 2 { self.guard[side] + DT } else { 0. };
            if self.guard[side] >= 5. {
                self.guard[side] = 0.;
                self.foul(side * 3, 5, 5.)
            }
        }
    }
    /// Does robot `o` commit a contact foul against robot `w`?
    fn judge(&mut self, o: usize, w: usize, touch: bool, t: f64, rem: f64) {
        let side = self.bots[w].side;
        let (a, b) = (own(side, self.bots[o].b.p), own(side, self.bots[w].b.p));
        if touch {
            let fresh = t - self.contact[o][w] > 3.;
            self.contact[o][w] = t;
            if fresh {
                let f = if self.auto() && a.x < L / 2. - R {
                    Some((0, 5.))
                } else if self.auto() {
                    None
                } else if self.bots[w].stage.is_some() || rem <= 20. && (on_stage_zone(a) || on_stage_zone(b)) {
                    Some((3, 10.))
                } else if in_source(a) || in_source(b) || in_amp(a) || in_amp(b) {
                    Some((1, 5.))
                } else if rem > 20. && on_podium(b) {
                    Some((2, 5.))
                } else { None };
                if let Some((k, n)) = f {
                    self.foul(o, k, n)
                }
            }
        }
        let trying = self.bots[w].job.is_some_and(|j| !j.working && !matches!(j.act, WAIT | DEFEND | BLOCK)
            && (j.act != STAY || self.bots[w].b.p.dist(j.p) > 0.5));
        let aggressor = self.bots[o].job.is_some_and(|j| matches!(j.act, DEFEND | BLOCK | GO | STAY | PARK))
            || self.programmed(o / 3) && self.bots[o].job.is_none();
        let slow = self.pace(w) < 0.6;
        let q = &mut self.pin[o][w];
        if q.0 == 0. {
            if touch && trying && aggressor && slow {
                *q = (DT, 0., b)
            }
            return;
        }
        if a.dist(b) > 1.83 || b.dist(q.2) > 1.83 {
            q.1 += DT;
            if q.1 > 5. { *q = (0., 0., b) }
        } else {
            q.1 = 0.;
            let before = q.0;
            q.0 += DT;
            for k in 1..20 {
                let at = 5. * k as f64;
                if before < at && q.0 >= at {
                    return self.foul(o, 4, if k == 1 { 2. } else { 5. });
                }
            }
        }
    }
    /// The latest throw of this note.
    fn pass_of(&mut self, note: usize) -> Option<&mut Pass> {
        self.stats.passes.iter_mut().rev().find(|p| p.note == note)
    }
    /// Where a passed note ends that would come to rest at `to` on average. It touches down one mean roll earlier, as the
    /// passer allows for it, and rolls on by 0 to 2 times the mean, up to 0.4 times the mean to either side. A robot that it
    /// lands on or rolls into throws it back by 0.5 to 1.5 times the mean bounce, anywhere on the side it came from.
    /// All of it is counted at the moment of landing: `SETTLE` is its time.
    fn ground(&mut self, n: usize, to: V) -> V {
        let [roll, bounce] = self.landing;
        let way = self.pass_of(n).map_or(V::ZERO, |p| (p.aim - p.from).unit());
        let [a, b, c, d] = [0; 4].map(|_| self.floor.draw());
        let from = to - way * roll;
        let end = from + way * (2. * roll * a) + way.perp() * (0.4 * roll * (2. * b - 1.));
        let field = &maps()[0].field;
        const TOUCH: f64 = R + 0.18;
        if bounce > 0. {
            for k in 0..=20 {
                let p = from + (end - from) * (k as f64 / 20.);
                // The nearest robot it touches.
                let near = self.bots.iter().map(|b| b.b.p).min_by(|a, b| a.dist(p).total_cmp(&b.dist(p))).unwrap();
                if near.dist(p) < TOUCH {
                    let off = if near.dist(p) > 1e-6 { (p - near).unit() } else { way * -1. };
                    let turn = (c - 0.5) * std::f64::consts::PI;
                    let off = off * sim_core::math::cos(turn) + off.perp() * sim_core::math::sin(turn);
                    return field.clamp(near + off * (TOUCH + bounce * (0.5 + d)), 0.2);
                }
            }
        }
        field.clamp(end, 0.2)
    }
    fn flights(&mut self) {
        let t = self.t();
        for n in 0..self.notes.len() {
            match self.notes[n] {
                Note::Pass { t: at, to, .. } if t >= at => {
                    let to = if self.landing == [0.; 2] { to } else { self.ground(n, to) };
                    self.notes[n] = Note::Floor(to);
                    if let Some(p) = self.pass_of(n) { p.landed = Some(to) }
                }
                Note::Shot { side, t: at, good, auto, amped, from } if t >= at => {
                    if good {
                        self.notes[n] = Note::Scored;
                        if auto {
                            self.award(side, 1, 5.)
                        } else if amped && self.amp_left[side] > 0 {
                            self.amp_left[side] -= 1;
                            self.stats.windows[side][1] += 1;
                            self.award(side, 5, 5.)
                        } else {
                            self.award(side, 4, 2.)
                        }
                        continue;
                    }
                    let r = &mut self.human[side];
                    let (a, b, c) = (r.draw(), r.draw(), r.draw());
                    let far = own(side, from).dist(SPEAKER) > 2.;
                    self.notes[n] = if a < 0.12 { Note::Lost } else {
                        let q = v(0.8 + b * if far { 3. } else { 1.8 }, SPEAKER.y + (c - 0.5) * if far { 4. } else { 2.4 });
                        let q = if q.dist(v(0.1, 5.555)) < 1.05 { v(1.25, q.y) } else { q };
                        Note::Floor(own(side, q))
                    };
                }
                _ => {}
            }
        }
    }
    /// Bookkeeping of one robot after its decision. A robot that got nowhere for a second gives up.
    fn track(&mut self, i: usize) {
        let t = self.t();
        let pace = self.pace(i);
        let b = &mut self.bots[i];
        let a = b.job.map_or(ALL, |j| j.act);
        self.stats.ticks[b.side][a] += 1;
        // Standing ready for a note in the air is not being stuck.
        let ready = b.job.is_some_and(|j| j.act == PICK && b.b.p.dist(j.p) < 0.35 && matches!(self.notes[j.target], Note::Pass { .. })
            || j.act == SOURCE && b.b.p.dist(j.p) < 1.2 && physics().ground >= 0.) || b.job.is_none() && matches!(self.control[b.side], Control::Program(_));
        let busy = ready || b.stage.is_some() || b.down > 0.
            || b.job.is_some_and(|j| j.working || matches!(j.act, WAIT | DEFEND | BLOCK | STAY));
        if !busy && pace < 0.1 {
            b.still += 1;
            if b.still == 10 { self.stats.idle[b.side] += 0.5 } else if b.still > 10 { self.stats.idle[b.side] += DT }
            self.stats.longest = self.stats.longest.max(b.still as f64 * DT);
            if b.still % 40 == 0 { let m = format!("## stopped {:.1}s {:?} at {:.2},{:.2} job {:?}", b.still as f64 * DT, b.touched, b.b.p.x, b.b.p.y, b.job.map(|j| (NAMES[j.act], j.target, j.p.x, j.p.y, j.working))); self.say(i, || m) }
        } else {
            b.still = 0
        }
        // A replacement job can be blocked too. Keep reporting failed attempts to the joint coach.
        let still = self.bots[i].still;
        if (still == 20 || (self.ahead(i / 3) && still > 20 && still % 20 == 0)) && let Some(j) = self.bots[i].job {
            self.bots[i].blocked = ((j.act, j.target), t + 2.);
            self.finish(i, false);
        }
    }
    pub fn step(&mut self) {
        let on = self.tick < AUTO || self.tick >= AUTO + GAP;
        if self.tick == AUTO {
            for i in 0..6 { self.bots[i].job = None; self.bots[i].decide = 0. }
        }
        if on {
            self.look();
            if self.pressure.on { self.watch() }
            if self.tick % 5 == 0 {
                self.humans(0);
                self.humans(1);
            }
            let t = self.t();
            for k in 0..6 {
                // Alternate which side is served first.
                let i = if self.tick % 2 == 0 { k } else { 5 - k };
                self.act(i);
                self.bots[i].down = (self.bots[i].down - DT).max(0.);
                if self.ahead(i / 3) {
                    continue;
                }
                let free = match self.bots[i].job {
                    None => true,
                    Some(j) => t >= self.bots[i].decide
                        && (!j.working || self.bots[i].stage.is_some() || matches!(j.act, WAIT | PARK | BLOCK | DEFEND)),
                };
                if free && self.bots[i].down <= 0. {
                    self.decide(i)
                }
                self.track(i)
            }
            // A joint coach sees everyone's progress first. Both teams decide before either moves.
            let plans = [0, 1].map(|side| if self.joint(side) { self.propose(side) } else { None });
            for (side, plan) in plans.into_iter().enumerate() {
                if let Some(plan) = plan { self.carry_out(side, plan) }
                if self.programmed(side) { self.run_programs(side) }
                if self.ahead(side) {
                    for i in side * 3..side * 3 + 3 { self.track(i) }
                }
            }
            if self.tick % 2 == 0 { self.drive() }
        } else {
            for b in &mut self.bots { b.b.want = V::ZERO }
        }
        for b in &mut self.bots {
            if b.stage.is_none() { b.b.advance(DT, false) }
        }
        self.contacts();
        if self.pressure.on {
            self.lanes();
            if on && !self.quiet { self.measure() }
        }
        self.flights();
        if self.tick % 10 == 0 { self.describe() }
        if self.auto() {
            for i in 0..6 {
                let b = &mut self.bots[i];
                if !b.left_zone && own(b.side, b.b.p).x - R > START_X {
                    b.left_zone = true;
                    let s = b.side;
                    self.award(s, 0, 2.)
                }
            }
        }
        self.tick += 1;
    }
    pub fn play(&mut self) {
        while self.tick < TICKS {
            self.step()
        }
        // Notes already in the air still count (6.5 B); robots are off.
        for _ in 0..100 { self.flights_only() }
        self.stage();
    }
    /// A moment after the match, when only notes still move.
    pub(crate) fn flights_only(&mut self) {
        self.flights();
        self.tick += 1;
    }
    pub fn stage(&mut self) {
        for side in 0..2 {
            for chain in 0..3 {
                let n = self.bots.iter().filter(|b| b.side == side && b.stage.is_some_and(|s| s.0 == chain)).count() as f64;
                if n > 0. {
                    let c = if self.lit[side][chain] { (8, 4.) } else { (7, 3.) };
                    self.award(side, c.0, c.1 * n);
                    self.award(side, 9, 2. * (n - 1.));
                }
            }
            let parked = self.bots.iter().filter(|b| b.side == side && b.stage.is_none() && on_stage_zone(own(side, b.b.p))).count();
            self.award(side, 6, parked as f64)
        }
    }
    /// 107 notes: everything staged is somewhere.
    pub fn count(&self) -> usize {
        self.supply[0] + self.supply[1] + self.notes.iter().filter(|n| **n != Note::Unused).count()
    }
    pub fn set_clock(&mut self, tick: usize) {
        self.tick = tick
    }
    pub fn force_contact(&mut self, o: usize, w: usize, a: V, b: V) {
        let side = self.bots[w].side;
        self.bots[o].b.p = own(side, a);
        self.bots[w].b.p = own(side, b);
        self.contacts()
    }
}
