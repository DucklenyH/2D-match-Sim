//! Fuel, robots, rules and low-level driving. Decisions come from `decide`.
use crate::decide::{self, Brain, Cand};
use crate::field::*;
use crate::roster::Robot;
use serde::{Deserialize, Serialize};
use sim_core::traffic::{Driver, steer_in};
use sim_core::{Body, Field, Random, V, v};

pub const ACTIONS: usize = 13;
pub const NAMES: [&str; ACTIONS] = [
    "collect", "score", "sweep_score", "sweep_pass", "pass", "stage", "mark", "block", "climb",
    "outpost", "human_throw", "human_dump", "human_keep",
];
pub const COLLECT: u8 = 0;
pub const SCORE: u8 = 1;
pub const SWEEP_SCORE: u8 = 2;
pub const SWEEP_PASS: u8 = 3;
pub const PASS: u8 = 4;
pub const STAGE: u8 = 5;
pub const MARK: u8 = 6;
pub const BLOCK: u8 = 7;
pub const CLIMB: u8 = 8;
pub const OUTPOST: u8 = 9;
pub const THROW: u8 = 10;
pub const DUMP: u8 = 11;
pub const KEEP: u8 = 12;
/// The target of MARK after the three rivals: hold the rival alliance zone and bother whoever is there.
pub const ZONE: u8 = 3;

/// Places to shoot from, seen from the own side.
pub const SPOTS: [V; 6] = [
    v(3.45, 0.75), v(3.0, 2.3), v(2.5, 3.3), v(2.5, 4.8), v(3.0, 5.8), v(3.45, 7.3),
];
/// Where a pass is aimed: three in the own zone, two in the own neutral half.
pub const LANDINGS: [V; 5] = [v(2.4, 1.6), v(2.7, 4.0), v(2.4, 6.4), v(6.6, 2.0), v(6.6, 6.1)];

/// The guesses a field test should replace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Physics {
    pub hit_shift: f64,
    pub miss: (f64, f64),
    pub pass_roll: (f64, f64),
    pub contact_hit: f64,
    pub intake: f64,
    pub human_hit: f64,
    pub human_rate: f64,
    pub climb_time: f64,
    /// Turrets fire at the hub while driving faster than `MOVING`. Off: they slow down and stop for it.
    pub moving_shots: bool,
    /// Turrets fire at the hub during a collect job and keep their aim between pickups. Off restores the rules
    /// from before the turret change. Fixed shooters never did either.
    pub collect_shots: bool,
    /// A loaded scorer in range brakes and locks its wheels when a rival is nearer than this, in metres.
    pub brace_distance: f64,
    /// Locked wheels resist a push once the robot is slower than this, in m/s.
    pub brace_speed: f64,
    /// Resistance of locked wheels to a push, against 1 for rolling ones.
    pub brace_ratio: f64,
    /// Firing rate at the hub while a rival touches the robot, as a share of the normal one.
    pub contact_rate: f64,
    /// Seconds a robot stands after it gets a different job (driver delay). AUTO has none.
    pub reaction: f64,
    /// Every robot's firing rate, hopper and speed, as multiples of the roster's.
    pub shoot: f64,
    pub hopper: f64,
    pub speed: f64,
    /// A marker never leaves the rival alliance zone: it waits there for its rival.
    pub mark_zone: bool,
    /// Every robot fits under the trench.
    pub low: bool,
    /// Robots do not count themselves as traffic, allow for the turns into a trench and do not back out of a passage
    /// whose side they touch.
    pub trench_fix: bool,
    /// A joint coach whose policy has the two rows for it is offered MARK with the target ZONE.
    pub zone_job: bool,
    /// A marker has no right of way over the robot it marks. Otherwise that robot always gives way.
    pub equal_way: bool,
}
impl Default for Physics {
    fn default() -> Self {
        Self {
            hit_shift: 0.,
            miss: (0.7, 2.2),
            pass_roll: (0.3, 1.5),
            contact_hit: 0.85,
            intake: 1.,
            human_hit: 0.35,
            human_rate: 0.5,
            climb_time: 1.,
            moving_shots: true,
            collect_shots: true,
            brace_distance: 1.5,
            brace_speed: 0.25,
            brace_ratio: 4.,
            contact_rate: 1.,
            reaction: 0.,
            shoot: 1.,
            hopper: 1.,
            speed: 1.,
            mark_zone: false,
            low: false,
            trench_fix: false,
            zone_job: false,
            equal_way: false,
        }
    }
}
/// Settings of the coach commands, each with its range.
pub const SETTINGS: [(&str, std::ops::RangeInclusive<f64>); 19] = [
    ("TRIAL26_MOVING_SHOTS", 0. ..=1.),
    ("TRIAL26_COLLECT_SHOTS", 0. ..=1.),
    ("TRIAL26_BRACE_DISTANCE", 0. ..=20.),
    ("TRIAL26_BRACE_SPEED", 0. ..=10.),
    ("TRIAL26_BRACE_RATIO", 1. ..=100.),
    ("TRIAL26_CONTACT", 0. ..=1.),
    ("TRIAL26_INTAKE", 0.05..=10.),
    ("TRIAL26_PASS_ROLL", 0.3..=10.),
    ("TRIAL26_HIT_SHIFT", -0.9..=0.3),
    ("TRIAL26_CONTACT_RATE", 0. ..=1.),
    ("TRIAL26_REACTION", 0. ..=5.),
    ("TRIAL26_SHOOT", 0.1..=5.),
    ("TRIAL26_HOPPER", 0.1..=5.),
    ("TRIAL26_SPEED", 0.3..=2.),
    ("TRIAL26_LOW", 0. ..=1.),
    ("TRIAL26_MARK_ZONE", 0. ..=1.),
    ("TRIAL26_TRENCH_FIX", 0. ..=1.),
    ("TRIAL26_ZONE_JOB", 0. ..=1.),
    ("TRIAL26_EQUAL_WAY", 0. ..=1.),
];
impl Physics {
    /// Normal physics with the given settings changed. A misspelt or impossible setting is an error.
    pub fn with(settings: impl IntoIterator<Item = (String, String)>) -> Result<Self, String> {
        let mut p = Self::default();
        for (k, text) in settings {
            let Some((_, range)) = SETTINGS.iter().find(|s| s.0 == k) else { return Err(format!("unknown setting {k}")) };
            let v: f64 = text.parse().map_err(|_| format!("{k}={text} is not a number"))?;
            if !range.contains(&v) {
                return Err(format!("{k}={text} is outside {range:?}"));
            }
            let on = || if v == 0. || v == 1. { Ok(v == 1.) } else { Err(format!("{k} is 0 or 1")) };
            match k.as_str() {
                "TRIAL26_MOVING_SHOTS" => p.moving_shots = on()?,
                "TRIAL26_COLLECT_SHOTS" => p.collect_shots = on()?,
                "TRIAL26_BRACE_DISTANCE" => p.brace_distance = v,
                "TRIAL26_BRACE_SPEED" => p.brace_speed = v,
                "TRIAL26_BRACE_RATIO" => p.brace_ratio = v,
                "TRIAL26_CONTACT" => p.contact_hit = v,
                "TRIAL26_INTAKE" => p.intake = v,
                "TRIAL26_PASS_ROLL" => p.pass_roll.1 = v,
                "TRIAL26_HIT_SHIFT" => p.hit_shift = v,
                "TRIAL26_CONTACT_RATE" => p.contact_rate = v,
                "TRIAL26_REACTION" => p.reaction = v,
                "TRIAL26_SHOOT" => p.shoot = v,
                "TRIAL26_HOPPER" => p.hopper = v,
                "TRIAL26_SPEED" => p.speed = v,
                "TRIAL26_LOW" => p.low = on()?,
                "TRIAL26_MARK_ZONE" => p.mark_zone = on()?,
                "TRIAL26_TRENCH_FIX" => p.trench_fix = on()?,
                "TRIAL26_ZONE_JOB" => p.zone_job = on()?,
                "TRIAL26_EQUAL_WAY" => p.equal_way = on()?,
                _ => unreachable!(),
            }
        }
        Ok(p)
    }
    pub fn from_env() -> Self {
        let set = std::env::vars_os().filter_map(|(k, v)| {
            // Windows names are not case sensitive.
            let k = k.to_string_lossy().to_uppercase();
            k.starts_with("TRIAL26_").then(|| (k, v.to_string_lossy().into_owned()))
        });
        Self::with(set).unwrap_or_else(|e| panic!("{e}"))
    }
    /// What differs from normal.
    pub fn name(&self) -> String {
        let (now, usual) = (serde_json::json!(self), serde_json::json!(Self::default()));
        let list: Vec<String> = now.as_object().unwrap().iter().filter(|(k, v)| usual[*k] != **v).map(|(k, v)| format!("{k}={v}")).collect();
        if list.is_empty() { "normal".into() } else { list.join(" ") }
    }
}
/// Above this pace a shot counts as fired on the move and is less accurate.
const MOVING: f64 = 0.6;
const ROLL: f64 = 1.2;
const HUB_RANGE: f64 = 5.2;
const PASS_RANGE: f64 = 9.5;
const HUB_DELAY: f64 = 0.9;
/// Between the tower and the hub of the alliance whose zone is held.
const ZONE_POST: V = v(2.8, 4.);
const TRENCH_TURNS: f64 = 0.35;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    Floor,
    Held(u8),
    Air { land: f64, to: V, kind: Kind },
    Hub { side: u8, out: f64 },
    Chute(u8),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Hit { side: u8, by: u8 },
    Loose { roll: f64 },
}
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub st: St,
    pub p: V,
    pub vel: V,
    /// Not before this time: fuel from a hub must touch something first (G408).
    pub free: f64,
    /// Alliance that last passed it into its own zone, plus one.
    pub passed: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tower {
    Off,
    Going { from: f64, start: u8, level: u8, slot: u8 },
    On { level: u8, slot: u8 },
    Leaving { until: f64 },
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
pub struct Choice {
    pub action: u8,
    pub target: u8,
}
#[derive(Clone)]
pub struct Bot {
    pub b: Body,
    pub load: Vec<u16>,
    pub choice: Choice,
    pub chosen: f64,
    pub decide: f64,
    pub done: bool,
    pub tower: Tower,
    pub dir: V,
    pub rng: Random,
    pub choice_rng: Random,
    pub form: f64,
    pub jam_until: f64,
    pub aim: f64,
    pub shots: f64,
    pub gulp: f64,
    pub gain_at: f64,
    pub skip: [(u8, f64); 2],
    pub flee: f64,
    pub mark: Option<usize>,
    way: V,
    way_until: f64,
    /// A fixed shooter that is nearly full turns to its target and empties.
    pub unload: bool,
    /// Time without progress although it wants to drive, and the sidestep that ends it.
    held: f64,
    dodge: (f64, V),
    /// Stands until then after a new job.
    react: f64,
    pub wants: bool,
}
#[derive(Clone, Default, Debug, Serialize)]
pub struct Stats {
    pub fuel_auto: u32,
    pub fuel_transition: u32,
    pub fuel_shifts: u32,
    pub fuel_endgame: u32,
    pub fuel_human: u32,
    pub fuel_dead: u32,
    pub tower_auto: u32,
    pub tower: u32,
    pub fouls_drawn: u32,
    pub shots: u32,
    pub turret_moving_shots: u32,
    pub turret_intake_shots: u32,
    pub turret_collect_shots: u32,
    pub hits: u32,
    pub passes: u32,
    pub passes_scored: u32,
    pub got_own: u32,
    pub got_neutral: u32,
    pub got_opponent: u32,
    pub got_outpost: u32,
    pub time: [f64; ACTIONS],
    pub time_dead: [f64; ACTIONS],
    pub picks: [u32; ACTIONS],
    pub still: f64,
    pub longest_still: f64,
    pub still_in: [f64; ACTIONS],
    pub contact: f64,
    pub partner_contact: f64,
    pub pins: u32,
    pub reserve_at_opening: Vec<u32>,
}
/// Counters behind the behaviour block of an evaluation. Kept apart from `Stats`, whose recorded form is fingerprinted.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Deeds {
    /// Fuel passed, by the landing it was aimed at.
    pub passes_to: [u32; LANDINGS.len()],
    /// Passed fuel that the same alliance picked up from the floor, once per pass.
    pub pass_collected: u32,
    /// Robot-seconds in which a pass was being fired.
    pub pass_seconds: f64,
    /// Robot-seconds sweeping at the place of a collect or sweep job with room in the hopper, and the fuel taken in them.
    pub pickup_seconds: f64,
    pub pickups: u32,
    /// Starts of a climb by the level it was for, and the climbs that got there. A slip does not end an attempt.
    pub climb_attempts: [u32; 3],
    pub climb_successes: [u32; 3],
    pub climb_slips: u32,
    /// Robot-seconds in which the rival zone was held as a job of its own.
    pub zone_seconds: f64,
    /// Robots on each level at the end.
    pub final_levels: [u32; 3],
}
#[derive(Clone, Serialize)]
pub struct Log {
    pub t: f64,
    pub bot: u8,
    pub action: &'static str,
    pub target: u8,
    pub load: usize,
    pub score: [i32; 2],
    pub at: [f64; 2],
}

/// Places of the fuel on the floor, in the order of `balls`. Scanning these is much faster than scanning the fuel.
#[derive(Default)]
struct Floor {
    id: Vec<u16>,
    x: Vec<f64>,
    y: Vec<f64>,
}
impl Floor {
    fn clear(&mut self) {
        self.id.clear();
        self.x.clear();
        self.y.clear();
    }
    fn add(&mut self, id: usize, p: V) {
        self.id.push(id as u16);
        self.x.push(p.x);
        self.y.push(p.y);
    }
    fn list(&mut self, balls: &[Ball]) {
        self.clear();
        for (id, b) in balls.iter().enumerate() {
            if b.st == St::Floor {
                self.add(id, b.p)
            }
        }
    }
    /// The next fuel from `n` on that is in the box, borders included.
    fn next(&self, mut n: usize, x: [f64; 2], y: [f64; 2]) -> Option<usize> {
        let inside = |&a: &f64, &b: &f64| (a >= x[0]) & (a <= x[1]) & (b >= y[0]) & (b <= y[1]);
        // Whole groups without a hit are skipped at once.
        while let (Some(a), Some(b)) = (self.x.get(n..n + 8), self.y.get(n..n + 8)) {
            if a.iter().zip(b).fold(false, |hit, (a, b)| hit | inside(a, b)) {
                break;
            }
            n += 8
        }
        (n..self.x.len()).find(|&n| inside(&self.x[n], &self.y[n]))
    }
}

pub struct World<'a> {
    pub hw: [&'a Robot; 6],
    pub bots: [Bot; 6],
    pub balls: Vec<Ball>,
    pub t: f64,
    pub winner: usize,
    pub auto_fuel: [u32; 2],
    pub score: [i32; 2],
    pub stats: [Stats; 2],
    pub deeds: [Deeds; 2],
    floor: Floor,
    /// Passed fuel that nobody has picked up yet.
    relayed: Vec<bool>,
    /// Fuel on the floor per world cell: reachable by all, then in trenches.
    pub count: [[u16; CELLS]; 2],
    pub zone_stock: [u32; 2],
    pub human: [u8; 2],
    human_acc: [f64; 2],
    human_rng: [Random; 2],
    ball_rng: [Random; 2],
    pub physics: Physics,
    pin: [[f64; 6]; 6],
    pin_fouls: [[u8; 6]; 6],
    apart: [[f64; 6]; 6],
    tower_foul: [f64; 6],
    block_foul: [f64; 2],
    still: [f64; 6],
    arena: Field,
    coin: usize,
    /// Seconds that traffic adds to each passage (barrier, lane), as each robot sees it.
    pub busy: [[[f64; 4]; 2]; 6],
    pub log: Option<Vec<Log>>,
    pub frames: Option<Vec<serde_json::Value>>,
}

fn mix(seed: u32, k: u32) -> Random {
    let mut r = Random(seed.wrapping_mul(0x9e37_79b1) ^ k.wrapping_mul(0x85eb_ca6b));
    r.draw();
    r
}

impl<'a> World<'a> {
    pub fn new(hw: [&'a Robot; 6], seed: u32, physics: Physics) -> Self {
        let mut any = mix(seed, 1);
        let starts = [2.3, 4.035, 5.8];
        let bots = std::array::from_fn(|i| {
            let side = i / 3;
            let mut rng = mix(seed, 10 + i as u32);
            let p = rel(side, v(3.57, starts[i % 3]));
            let form = 1. + (rng.draw() + rng.draw() - 1.) * 0.1;
            Bot {
                b: Body {
                    p,
                    r: R,
                    speed: hw[i].speed,
                    accel: hw[i].accel,
                    side,
                    goal: None,
                    ..Body::default()
                },
                load: vec![],
                choice: Choice { action: STAGE, target: 1 },
                chosen: -9.,
                decide: 0.,
                done: true,
                tower: Tower::Off,
                dir: rel_dir(side, v(1., 0.)),
                rng,
                choice_rng: mix(seed, 30 + i as u32),
                form,
                jam_until: 0.,
                aim: 0.,
                shots: 0.,
                gulp: 0.,
                gain_at: 0.,
                skip: [(255, 0.); 2],
                flee: 0.,
                mark: None,
                way: p,
                way_until: 0.,
                wants: false,
                unload: false,
                held: 0.,
                dodge: (0., p),
                react: 0.,
            }
        });
        let mut balls = Vec::with_capacity(504);
        let mut put = |st: St, p: V| {
            balls.push(Ball { st, p, vel: V::ZERO, free: 0., passed: 0 });
            (balls.len() - 1) as u16
        };
        let mut bots: [Bot; 6] = bots;
        for (i, b) in bots.iter_mut().enumerate() {
            for _ in 0..8 {
                let id = put(St::Held(i as u8), b.b.p);
                b.load.push(id);
            }
        }
        for side in 0..2 {
            for k in 0..24 {
                put(St::Chute(side as u8), rel(side, v(0., 0.66)));
                let p = v(0.09 + (k % 4) as f64 * 0.16, 5.98 - 0.4 + (k / 4) as f64 * 0.16);
                put(St::Floor, rel(side, p));
            }
        }
        for k in 0..360 {
            let (row, col) = ((k % 12) as f64, (k / 12) as f64);
            let p = v(
                W / 2. - 0.84 + row * 0.1525 + (any.draw() - 0.5) * 0.05,
                H / 2. - 2.42 + col * 0.167 + (any.draw() - 0.5) * 0.05,
            );
            put(St::Floor, p);
        }
        let mut w = World {
            relayed: vec![false; balls.len()],
            deeds: Default::default(),
            hw,
            bots,
            floor: Floor::default(),
            balls,
            t: 0.,
            winner: 0,
            auto_fuel: [0; 2],
            score: [0; 2],
            stats: Default::default(),
            count: [[0; CELLS]; 2],
            zone_stock: [0; 2],
            human: [KEEP; 2],
            human_acc: [0.; 2],
            human_rng: [mix(seed, 50), mix(seed, 51)],
            ball_rng: [mix(seed, 60), mix(seed, 61)],
            physics,
            pin: [[0.; 6]; 6],
            pin_fouls: [[0; 6]; 6],
            apart: [[0.; 6]; 6],
            tower_foul: [-9.; 6],
            block_foul: [0.; 2],
            still: [0.; 6],
            arena: Field { size: v(W, H), solids: vec![] },
            coin: any.index(2),
            busy: [[[0.; 4]; 2]; 6],
            log: None,
            frames: None,
        };
        w.floor.list(&w.balls);
        w.survey();
        w
    }

    pub fn enabled(&self) -> bool {
        self.t < AUTO_END || (self.t >= TELEOP && self.t < END)
    }
    pub fn auto(&self) -> bool {
        self.t < TELEOP
    }
    /// Seconds in which robots can still act in this period.
    pub fn left(&self) -> f64 {
        if self.auto() { (AUTO_END - self.t).max(0.) } else { (END - self.t).max(0.) }
    }
    pub fn active(&self, side: usize) -> bool {
        active(side, self.winner, self.t)
    }
    /// Share of the given time in which fuel of this side counts.
    pub fn window(&self, side: usize, from: f64, to: f64) -> f64 {
        let at = |k: usize| from + (to - from) * (k as f64 + 0.5) / 5.;
        let lit = |t: f64| (t < AUTO_END || t >= TELEOP) && t < END && counts(side, self.winner, t + 1.2);
        // Every comparison in `lit` is between a fixed time and one that grows with `t`. If as many hold for the first
        // moment as for the last, all five moments are alike.
        let stage = |t: f64| {
            let (u, steps) = (t + 1.2, [SHIFTS, 58., 83., 108., ENDGAME, END, FINAL]);
            let passed = |t: f64| steps.iter().fold(0, |n, &s| n + (t >= s) as u32);
            passed(u) + passed(u - GRACE) + (t >= AUTO_END) as u32 + (t >= TELEOP) as u32 + (t >= END) as u32
        };
        if from <= to && stage(at(0)) == stage(at(4)) {
            return lit(at(0)) as u8 as f64;
        }
        (0..5).filter(|&k| lit(at(k))).count() as f64 / 5.
    }
    /// Floor counts, zone stocks and crowding of passages.
    fn survey(&mut self) {
        self.count = [[0; CELLS]; 2];
        self.zone_stock = [0; 2];
        for (&x, &y) in self.floor.x.iter().zip(&self.floor.y) {
            let p = v(x, y);
            self.count[in_trench(p) as usize][cell(p)] += 1;
            self.zone_stock[0] += (x < LINE) as u32;
            self.zone_stock[1] += (x > W - LINE) as u32;
        }
        // With the fix: what the turns into a trench add to the plain way, measured on free crossings.
        let turns = if self.physics.trench_fix { TRENCH_TURNS } else { 0. };
        self.busy = [[[turns, 0., 0., turns]; 2]; 6];
        for me in 0..6 {
            for (i, o) in self.bots.iter().enumerate() {
                if self.physics.trench_fix && i == me {
                    continue;
                }
                for k in 0..2 {
                    let x = if k == 0 { HUB.x } else { W - HUB.x };
                    if (o.b.p.x - x).abs() < 1.1 {
                        for (l, lane) in LANES.iter().enumerate() {
                            if (o.b.p.y - lane.0).abs() < 0.8 {
                                let block = i / 3 != me / 3 && o.b.pace < 0.8;
                                self.busy[me][k][l] += if block { 2.5 } else { 0.5 }
                            }
                        }
                    }
                }
            }
        }
    }
    /// Fuel in a world cell that this robot can pick up.
    pub fn stock(&self, i: usize, k: usize) -> u16 {
        self.count[0][k] + if self.hw[i].tall { 0 } else { self.count[1][k] }
    }
    pub fn slot_place(side: usize, slot: u8) -> V {
        let half = 0.5 + R + 0.04;
        rel(
            side,
            [v(TOWER_X + R + 0.04, TOWER_Y), v(0.72, TOWER_Y - half), v(0.72, TOWER_Y + half)][slot as usize],
        )
    }
    /// Nearest free side of the own tower. A partner on it, or nearer and on the way, has it.
    pub fn slot(&self, i: usize) -> Option<u8> {
        let side = i / 3;
        match self.bots[i].tower {
            Tower::Going { slot, .. } | Tower::On { slot, .. } => return Some(slot),
            _ => {}
        }
        let me = self.bots[i].b.p;
        (0..3u8)
            .filter(|&s| {
                let q = Self::slot_place(side, s);
                (side * 3..side * 3 + 3).filter(|&j| j != i).all(|j| {
                    let o = &self.bots[j];
                    match o.tower {
                        Tower::Going { slot, .. } | Tower::On { slot, .. } => slot != s,
                        _ => {
                            !(o.choice.action == CLIMB
                                && o.b.goal == Some(q)
                                && (o.b.p.dist(q), j) < (me.dist(q), i))
                        }
                    }
                })
            })
            .min_by(|&a, &b| {
                let d = |s| me.dist(Self::slot_place(side, s));
                d(a).total_cmp(&d(b))
            })
    }
    pub fn climb_seconds(&self, i: usize, level: u8) -> f64 {
        let own = self.hw[i].climb_time[level as usize - 1] * self.physics.climb_time;
        let now = match self.bots[i].tower {
            Tower::On { level, .. } if level > 0 => self.hw[i].climb_time[level as usize - 1] * self.physics.climb_time,
            _ => 0.,
        };
        (own - now).max(0.)
    }

    /// Where the chosen job happens, in the world.
    pub fn place(&self, i: usize, c: Choice) -> V {
        let side = i / 3;
        match c.action {
            COLLECT | SWEEP_SCORE | SWEEP_PASS => rel(side, cell_center(c.target as usize)),
            SCORE | STAGE => rel(side, SPOTS[c.target as usize]),
            PASS => rel(side, LANDINGS[c.target as usize]),
            MARK if c.target == ZONE => rel(1 - side, ZONE_POST),
            MARK => self.bots[(1 - side) * 3 + c.target as usize].b.p,
            BLOCK => rel(1 - side, v(HUB.x, LANES[c.target as usize].0)),
            CLIMB => self.slot(i).map_or(self.bots[i].b.p, |s| Self::slot_place(side, s)),
            _ => rel(side, v(R + 0.03, 0.66)),
        }
    }

    pub fn step(&mut self, tick: usize, brains: [&Brain; 2]) {
        self.t = tick as f64 * DT;
        let t = self.t;
        if tick == (TELEOP / DT).round() as usize {
            // AUTO is settled: tower points and the order of the shifts.
            for side in 0..2 {
                let mut n = 0;
                for i in side * 3..side * 3 + 3 {
                    if self.level(i) >= 1 && n < 2 {
                        n += 1;
                        self.stats[side].tower_auto += 15;
                        self.score[side] += 15;
                    }
                }
            }
            self.winner = match self.auto_fuel[0].cmp(&self.auto_fuel[1]) {
                std::cmp::Ordering::Greater => 0,
                std::cmp::Ordering::Less => 1,
                _ => self.coin,
            };
            for b in &mut self.bots {
                b.done = true;
                if let Tower::Going { from, .. } = &mut b.tower {
                    *from += TELEOP - AUTO_END
                }
            }
        }
        for side in 0..2 {
            let on = |t: f64| t >= SHIFTS && active(side, self.winner, t);
            if t >= SHIFTS && on(t) && !on(t - DT) && t < END {
                let n = self.zone_stock[side];
                self.stats[side].reserve_at_opening.push(n)
            }
        }
        self.fuel_step();
        if self.enabled() {
            if tick % 2 == 0 {
                self.survey();
            }
            let order: [usize; 6] = if tick % 2 == 0 { [0, 3, 1, 4, 2, 5] } else { [5, 2, 4, 1, 3, 0] };
            // Both joint coaches observe the same pre-dispatch snapshot.
            let plans: [_; 2] = std::array::from_fn(|side| {
                let mut rng = self.bots[side * 3].choice_rng;
                let plan = decide::joint_decision(self, side, brains[side], &mut rng);
                self.bots[side * 3].choice_rng = rng;
                plan
            });
            for &i in &order {
                if !decide::is_joint(brains[i / 3]) {
                    self.think(i, brains[i / 3]);
                }
            }
            for (side, plan) in plans.into_iter().enumerate() {
                if let Some(orders) = plan {
                    for (k, next) in orders.into_iter().enumerate() {
                        let i = side * 3 + k;
                        if !matches!(self.bots[i].tower, Tower::Leaving { .. }) {
                            self.dispatch(i, next);
                        }
                    }
                }
            }
            let first = tick % 2;
            for side in [first, 1 - first] {
                self.human_step(side, brains[side], tick);
            }
            self.drive();
            for &i in &order {
                self.work(i);
            }
            self.contacts();
        } else {
            for b in &mut self.bots {
                b.b.vel = V::ZERO;
                b.b.pace = 0.
            }
        }
        if tick % 10 == 0
            && let Some(f) = &mut self.frames
        {
            f.push(serde_json::json!({
                "t": t, "score": self.score, "stock": self.zone_stock,
                "bots": self.bots.iter().map(|b| serde_json::json!([
                    (b.b.p.x * 100.).round() / 100., (b.b.p.y * 100.).round() / 100., b.load.len(), NAMES[b.choice.action as usize]
                ])).collect::<Vec<_>>()
            }));
        }
    }
    pub fn level(&self, i: usize) -> u8 {
        match self.bots[i].tower {
            Tower::On { level, .. } => level,
            // Stages already passed on the way to a higher level.
            Tower::Going { from, start, level, .. } => {
                let need = |l: u8| self.hw[i].climb_time[l as usize - 1];
                let base = if start > 0 { need(start) } else { 0. };
                let spent = (self.t.min(END) - from) / self.physics.climb_time + base;
                (start.max(1)..level).filter(|&l| need(l) > 0. && spent >= need(l)).max().unwrap_or(start)
            }
            _ => 0,
        }
    }
    pub fn finish(&mut self) {
        self.t = FINAL;
        for i in 0..6 {
            let level = self.level(i) as usize;
            let points = [0, 10, 20, 30][level];
            if level > 0 {
                self.deeds[i / 3].final_levels[level - 1] += 1
            }
            self.stats[i / 3].tower += points;
            self.score[i / 3] += points as i32;
        }
    }

    // ---- fuel ----
    /// Also lists the fuel on the floor. Afterwards the person at the outpost and `gather` keep the list up to date.
    fn fuel_step(&mut self) {
        let t = self.t;
        self.floor.clear();
        for id in 0..self.balls.len() {
            // Most fuel rests.
            match self.balls[id].st {
                St::Floor if self.balls[id].vel.sq() <= 0. => {
                    self.floor.add(id, self.balls[id].p);
                    continue;
                }
                St::Air { land, .. } if t < land => continue,
                St::Hub { out, .. } if t < out => continue,
                St::Held(_) | St::Chute(_) => continue,
                _ => {}
            }
            let mut b = self.balls[id];
            match b.st {
                St::Floor => {
                    let pace = b.vel.len();
                    let mut p = b.p + b.vel * DT;
                    if p.x < BALL || p.x > W - BALL {
                        b.vel.x *= -0.5
                    }
                    if p.y < BALL || p.y > H - BALL {
                        b.vel.y *= -0.5
                    }
                    p = v(p.x.clamp(BALL, W - BALL), p.y.clamp(BALL, H - BALL));
                    if ball_wall(p) {
                        if ball_wall(v(p.x, b.p.y)) {
                            b.vel.x *= -0.4;
                            p.x = b.p.x
                        }
                        if ball_wall(p) {
                            b.vel.y *= -0.4;
                            p.y = b.p.y
                        }
                    }
                    b.p = out_of_walls(p);
                    b.vel = b.vel * ((pace - ROLL * DT).max(0.) / pace);
                }
                St::Air { land, to, kind } if t >= land => match kind {
                    Kind::Hit { side, by } => {
                        let s = side as usize;
                        self.enter_hub(s, by, b.passed);
                        b.passed = 0;
                        b.st = St::Hub { side, out: t + HUB_DELAY };
                        b.p = rel(s, HUB);
                    }
                    Kind::Loose { roll } => {
                        let d = (to - b.p).unit();
                        b.p = out_of_walls(v(to.x.clamp(BALL, W - BALL), to.y.clamp(BALL, H - BALL)));
                        b.vel = d * (2. * ROLL * roll).sqrt();
                        b.st = St::Floor;
                        b.free = t;
                    }
                },
                St::Hub { side, out } if t >= out => {
                    let s = side as usize;
                    let r = &mut self.ball_rng[s];
                    let fan = r.index(4) as f64;
                    let a = -0.7 + (fan + r.draw()) * 0.35;
                    let far = 0.8 + 2.7 * r.draw();
                    let y = HUB.y + (fan - 1.5) * 0.25;
                    b.p = rel(s, v(BACK + 0.08, y));
                    b.vel = rel_dir(s, v(a.cos(), a.sin())) * (2. * ROLL * far).sqrt();
                    b.st = St::Floor;
                    b.free = t + 0.4;
                }
                _ => continue,
            }
            if b.st == St::Floor {
                self.floor.add(id, b.p)
            }
            self.balls[id] = b;
        }
    }
    fn enter_hub(&mut self, side: usize, by: u8, passed: u8) {
        let t = self.t;
        let s = &mut self.stats[side];
        s.hits += (by < 6) as u32;
        if !counts(side, self.winner, t) {
            s.fuel_dead += 1;
            return;
        }
        if t < TELEOP {
            self.auto_fuel[side] += 1;
            s.fuel_auto += 1
        } else if t < SHIFTS {
            s.fuel_transition += 1
        } else if t < ENDGAME {
            s.fuel_shifts += 1
        } else {
            s.fuel_endgame += 1
        }
        s.fuel_human += (by >= 6) as u32;
        s.passes_scored += (passed as usize == side + 1) as u32;
        self.score[side] += 1;
    }
    /// A ball aimed at the own hub from `from`.
    fn at_hub(&mut self, side: usize, by: u8, id: usize, from: V, hit: f64) {
        let d = from.dist(rel(side, HUB));
        let (miss, t) = (self.physics.miss, self.t);
        let r = if by < 6 { &mut self.bots[by as usize].rng } else { &mut self.human_rng[side] };
        let good = r.draw() < hit;
        let (a, far) = (r.draw() * std::f64::consts::TAU, miss.0 + (miss.1 - miss.0) * r.draw());
        let kind = if good { Kind::Hit { side: side as u8, by } } else { Kind::Loose { roll: 0.3 } };
        let to = if good { rel(side, HUB) } else { rel(side, HUB) + v(a.cos(), a.sin()) * far };
        self.balls[id] = Ball {
            st: St::Air { land: t + 0.8 + 0.08 * d, to, kind },
            p: from,
            vel: V::ZERO,
            free: 0.,
            passed: self.balls[id].passed,
        };
    }

    // ---- decisions ----
    fn think(&mut self, i: usize, brain: &Brain) {
        let t = self.t;
        let b = &self.bots[i];
        if matches!(b.tower, Tower::Leaving { .. }) || !(b.done || t >= b.decide - 1e-9) {
            return;
        }
        let mut rng = b.choice_rng;
        let list = decide::candidates(self, i);
        let next = decide::choose(self, i, &list, brain, &mut rng);
        decide::recycle([list]);
        self.bots[i].choice_rng = rng;
        self.dispatch(i, next);
    }

    fn dispatch(&mut self, i: usize, next: Choice) {
        let t = self.t;
        let b = &mut self.bots[i];
        let old = b.choice;
        if b.done || next != old {
            b.chosen = t;
            b.react = if t >= TELEOP && next != old { t + self.physics.reaction } else { 0. };
            b.gain_at = t;
            let collects = self.physics.collect_shots;
            let tracks = |a| matches!(a, SCORE | SWEEP_SCORE) || (collects && self.hw[i].turret && a == COLLECT);
            if !tracks(next.action) || !tracks(old.action) {
                b.aim = 0.;
                if collects {
                    b.shots = 0.;
                }
            }
            b.way_until = 0.;
            self.stats[i / 3].picks[next.action as usize] += 1;
            let load = b.load.len();
            let at = [b.b.p.x, b.b.p.y];
            let score = self.score;
            if let Some(log) = &mut self.log {
                log.push(Log { t, bot: i as u8, action: NAMES[next.action as usize], target: next.target, load, score, at })
            }
        }
        let b = &mut self.bots[i];
        b.done = false;
        b.choice = next;
        b.decide = t + 1.;
        // Leaving the tower takes time.
        let stays = match b.tower {
            Tower::Going { level, .. } => next.action == CLIMB && next.target == level,
            Tower::On { level, .. } => next.action == CLIMB && next.target >= level,
            _ => true,
        };
        if !stays {
            b.tower = Tower::Leaving { until: t + if self.t < TELEOP { 1. } else { 2. } };
        }
    }
    fn human_step(&mut self, side: usize, brain: &Brain, tick: usize) {
        let has = self.balls.iter().any(|b| b.st == St::Chute(side as u8));
        if !has {
            return;
        }
        if tick % 20 == 0 {
            let list: Vec<Cand> = decide::human_candidates(self, side);
            let mut rng = self.human_rng[side];
            let c = decide::choose(self, side * 3 + 1, &list, brain, &mut rng);
            self.human_rng[side] = rng;
            if self.human[side] != c.action {
                self.stats[side].picks[c.action as usize] += 1
            }
            self.human[side] = c.action;
        }
        self.stats[side].time[self.human[side] as usize] += DT;
        if !self.active(side) {
            self.stats[side].time_dead[self.human[side] as usize] += DT
        }
        let rate = match self.human[side] {
            THROW => self.physics.human_rate,
            DUMP => 6.,
            _ => return,
        };
        self.human_acc[side] += rate * DT;
        if self.human_acc[side] < 1. {
            return;
        }
        self.human_acc[side] -= 1.;
        let id = self.balls.iter().position(|b| b.st == St::Chute(side as u8)).unwrap();
        if self.human[side] == THROW {
            self.at_hub(side, 6, id, rel(side, v(-0.5, 0.66)), self.physics.human_hit);
        } else {
            let r = &mut self.human_rng[side];
            let far = 0.5 + 2. * r.draw();
            let a = (r.draw() - 0.5) * 0.8;
            let b = &mut self.balls[id];
            b.st = St::Floor;
            b.p = rel(side, v(0.5, 0.66));
            b.vel = rel_dir(side, v(a.cos(), a.sin())) * (2. * ROLL * far).sqrt();
            b.free = self.t;
            self.floor.list(&self.balls);
        }
    }

    // ---- driving ----
    fn nearest_ball(&self, i: usize, k: usize) -> Option<V> {
        let me = &self.bots[i];
        let mut best = (f64::INFINITY, None);
        // A box slightly larger than the cell. The outer cells also hold everything beyond them.
        let span = |n: usize, of: usize, size: f64| {
            let edge = |n: usize| n as f64 * size / of as f64;
            [if n == 0 { f64::NEG_INFINITY } else { edge(n) - 1e-6 }, if n + 1 == of { f64::INFINITY } else { edge(n + 1) + 1e-6 }]
        };
        let (x, y) = (span(k / ROWS, COLS, W), span(k % ROWS, ROWS, H));
        let mut from = 0;
        while let Some(n) = self.floor.next(from, x, y) {
            from = n + 1;
            let p = v(self.floor.x[n], self.floor.y[n]);
            if self.hw[i].tall && in_trench(p) || cell(p) != k {
                continue;
            }
            // Prefer fuel ahead so that a sweep keeps going.
            let d = p - me.b.p;
            let l = d.len();
            let s = l - 0.35 * d.dot(me.dir) / l.max(0.1);
            if s < best.0 {
                best = (s, Some(p))
            }
        }
        best.1
    }
    fn enemy_near(&self, i: usize, distance: f64) -> bool {
        let start = (1 - i / 3) * 3;
        self.bots[start..start + 3].iter().any(|o| o.b.p.dist(self.bots[i].b.p) < distance)
    }

    /// The rival that a robot holding the zone goes for: near it, full and at home, and off the tower. A pinned one is
    /// released first. Only what can be seen counts.
    fn zone_rival(&self, i: usize, last: Option<usize>) -> Option<usize> {
        let (side, me) = (i / 3, self.bots[i].b.p);
        let foes = ((1 - side) * 3..(1 - side) * 3 + 3).filter(|&j| self.bots[j].tower == Tower::Off);
        if self.t < self.bots[i].flee {
            return foes.max_by(|&a, &b| self.pin[i][a].total_cmp(&self.pin[i][b]));
        }
        let worth = |j: usize| {
            let o = &self.bots[j];
            let away = (rel(1 - side, o.b.p).x - LINE).max(0.);
            o.load.len() as f64 / self.hw[j].hopper as f64 - 0.25 * (me.dist(o.b.p) + away) + if last == Some(j) { 0.3 } else { 0. }
        };
        foes.max_by(|&a, &b| worth(a).total_cmp(&worth(b)))
    }

    fn in_hub_range(&self, i: usize) -> bool {
        let p = rel(i / 3, self.bots[i].b.p);
        // Same zone and range limits for holding and firing.
        p.x - R < LINE && p.x < LINE + 0.1 && p.dist(HUB) <= HUB_RANGE
    }

    fn brace(&self, i: usize) -> bool {
        let b = &self.bots[i];
        matches!(b.choice.action, SCORE | SWEEP_SCORE) && b.tower == Tower::Off
            && !b.load.is_empty() && self.active(i / 3) && self.in_hub_range(i)
            && self.enemy_near(i, self.physics.brace_distance)
    }

    fn drive(&mut self) {
        // Brake before locking. A moving robot still has inertia.
        let brace: [bool; 6] = std::array::from_fn(|i| self.brace(i));
        let t = self.t;
        let slack = if self.physics.trench_fix { 0.08 } else { 0. };
        let snapshot: [V; 6] = std::array::from_fn(|i| self.bots[i].b.p);
        for i in 0..6 {
            let side = i / 3;
            let c = self.bots[i].choice;
            let tall = self.hw[i].tall;
            let mut goal = self.place(i, c);
            let mut top = self.hw[i].speed;
            let mut stop = true;
            let last = self.bots[i].mark.take();
            if let Tower::Leaving { until } = self.bots[i].tower
                && t >= until
            {
                self.bots[i].tower = Tower::Off;
                self.bots[i].done = true;
            }
            let docked = self.bots[i].tower != Tower::Off;
            // A turret that may not fire on the move has to slow down and unload, as a fixed shooter does.
            let halts = self.hw[i].turret && !self.physics.moving_shots;
            match c.action {
                COLLECT | SWEEP_SCORE | SWEEP_PASS => {
                    let k = cell(goal);
                    let (n, cap) = (self.bots[i].load.len(), self.hw[i].hopper);
                    let b = &mut self.bots[i];
                    b.unload = (c.action != COLLECT && !self.hw[i].turret || c.action == SWEEP_SCORE && halts) && (n >= cap || b.unload && n * 2 > cap);
                    let at = b.b.p;
                    if self.bots[i].unload && at.dist(goal) < 2.6 {
                        // Turn on the spot, creeping towards the target.
                        goal = if c.action == SWEEP_SCORE { rel(side, v(3.2, HUB.y)) } else { self.landing(side, at).map_or(goal, |k| rel(side, LANDINGS[k])) };
                        top = if halts { 0.5 } else { 0.8 };
                    } else if at.dist(goal) < 2.2 {
                        if let Some(q) = self.nearest_ball(i, k) {
                            goal = q;
                            stop = false;
                            top = top.min(if c.action == SWEEP_SCORE && !self.hw[i].turret { 1.5 } else { 2.6 });
                        }
                    }
                }
                PASS => {
                    let me = self.bots[i].b.p;
                    let d = me.dist(goal);
                    if d < PASS_RANGE - 0.3 && !on_bump(me) {
                        // In range: slow down, turn and fire while easing home.
                        top = 1.0
                    }
                }
                SCORE => {
                    let me = self.bots[i].b.p;
                    let near = me.dist(rel(side, HUB)) < 3.2 && rel(side, me).x < LINE - 0.1;
                    if near {
                        top = if self.hw[i].turret && !halts { 1.8 } else { 0.5 }
                    }
                }
                MARK if c.target == ZONE && self.zone_rival(i, last).is_none() => {}
                MARK => {
                    let zone = c.target == ZONE;
                    let k = if zone { self.zone_rival(i, last).unwrap() } else { (1 - side) * 3 + c.target as usize };
                    self.bots[i].mark = Some(k);
                    let o = &self.bots[k].b;
                    // Visible guess: a loaded robot heads for its hub.
                    let to = if self.bots[k].load.len() * 3 > self.hw[k].hopper { rel(1 - side, v(2.8, 4.)) } else { o.p + o.vel };
                    goal = o.p + (to - o.p).cap(1.).unit() * 0.45 + o.vel * 0.25;
                    if t < self.bots[i].flee {
                        // Release a pin: 6 ft away.
                        let away = self.bots[i].b.p - o.p;
                        goal = o.p + away.unit() * 2.4;
                        self.bots[i].mark = None;
                    }
                    if self.physics.mark_zone || zone {
                        let g = rel(1 - side, goal);
                        goal = rel(1 - side, v(g.x.clamp(TOWER_X + R + 0.1, LINE - R), g.y));
                    }
                }
                _ => {}
            }
            goal = v(goal.x.clamp(R, W - R), goal.y.clamp(R, H - R));
            if self.auto() {
                let g = rel(side, goal);
                goal = rel(side, v(g.x.min(AUTO_X), g.y));
            }
            let b = &mut self.bots[i];
            b.b.docked = docked;
            b.b.goal = Some(goal);
            if docked {
                b.b.vel = V::ZERO;
                b.b.want = V::ZERO;
                b.wants = false;
                continue;
            }
            if brace[i] || t < b.react {
                b.b.goal = Some(b.b.p);
                b.b.want = V::ZERO;
                b.wants = false;
                b.held = 0.;
                b.way_until = t;
                b.dodge.0 = t;
                continue;
            }
            if on_bump(b.b.p) {
                top = top.min(BUMP_SPEED)
            }
            // A guard at the edge of the zone touches the passage, where the router would hold it back. Its zone has no other obstacle than
            // the tower, which is behind it.
            let guard = c.action == MARK && (self.physics.mark_zone || c.target == ZONE) && (TOWER_X + R..LINE).contains(&rel(1 - side, b.b.p).x);
            let straight = b.b.p.dist(goal) < 1.2 && !stop || guard;
            if t >= b.way_until || b.b.p.dist(b.way) < 0.25 {
                b.way = if straight { goal } else { route_in(b.b.p, goal, self.hw[i].speed, tall, &self.busy[i], slack).1 };
                b.way_until = t + if straight { 0. } else { 0.3 };
            }
            if t < b.dodge.0 {
                b.way = b.dodge.1;
                b.way_until = t;
            }
            let d = b.way - b.b.p;
            let l = d.len();
            let last = b.way.dist(goal) < 0.05;
            let mut speed = top * b.form.min(1.05);
            if last && stop {
                speed = speed.min((1.6 * self.hw[i].accel * (l - 0.02).max(0.)).sqrt())
            } else if !last {
                speed = speed.min((1.6 * self.hw[i].accel * l).sqrt().max(1.6))
            }
            b.b.speed = top.max(1.);
            b.b.want = if l > 0.03 { d.unit() * speed } else { V::ZERO };
            b.wants = b.b.want.len() > 0.8;
        }
        let base: [Driver; 6] = std::array::from_fn(|i| Driver {
            b: self.bots[i].b,
            fixed: self.bots[i].b.docked || brace[i],
            ..Driver::default()
        });
        let mut out = [V::ZERO; 6];
        for i in 0..6 {
            if base[i].fixed {
                continue;
            }
            let mut d = base;
            for j in 0..6 {
                if i / 3 != j / 3 {
                    d[j].guessed = true;
                    // A marker seeks contact. Others drive as if a marker will not yield, unless the right of way is equal.
                    d[j].ignore = self.bots[i].mark == Some(j);
                    d[j].priority = (self.bots[j].mark == Some(i) && !self.physics.equal_way) as i32;
                }
            }
            let tall = self.hw[i].tall;
            out[i] = steer_in(i, &d, |p, r| clear(p, r, tall), DT, 0.1);
        }
        let auto = self.auto();
        for i in 0..6 {
            let tall = self.hw[i].tall;
            let b = &mut self.bots[i];
            if b.b.docked {
                continue;
            }
            b.b.want = out[i];
            b.b.advance(DT, false);
            if b.b.pace > 0.25 {
                b.dir = b.b.vel.unit()
            } else if matches!(b.choice.action, COLLECT | SWEEP_SCORE | SWEEP_PASS)
                && let Some(g) = b.b.goal
                && g.dist(b.b.p) > 0.05
            {
                // Turn the intake to a ball it is already next to.
                b.dir = (g - b.b.p).unit()
            }
            settle(b, tall, auto);
        }
        // Model locked wheels as a multiple of the resistance, never an immovable obstacle.
        let ratio = self.physics.brace_ratio;
        let locked: [bool; 6] = std::array::from_fn(|i| brace[i] && self.bots[i].b.vel.len() < self.physics.brace_speed);
        for a in 0..6 {
            for c in a + 1..6 {
                let (x, y) = self.bots.split_at_mut(c);
                let (p, q) = (&mut x[a], &mut y[0]);
                let share = match (locked[a], locked[c]) {
                    (true, false) => 1. / (1. + ratio),
                    (false, true) => ratio / (1. + ratio),
                    _ => 0.5,
                };
                if self.arena.resolve_weighted(&mut p.b, &mut q.b, 0.5, share).is_some() {
                    settle(p, self.hw[a].tall, auto);
                    settle(q, self.hw[c].tall, auto);
                }
            }
        }
        for i in 0..6 {
            let moved = self.bots[i].b.p.dist(snapshot[i]);
            self.bots[i].b.pace = moved / DT;
            let b = &mut self.bots[i];
            b.held = if b.wants && b.b.pace < 0.2 && b.choice.action != MARK { b.held + DT } else { (b.held - DT).max(0.) };
            if b.held > 1.2 && t >= b.dodge.0 {
                // Two robots that want each other's place: step aside in a free direction.
                b.held = 0.;
                let first = b.rng.draw() * 8.;
                for k in 0..8 {
                    let a = (first + k as f64 * 3.) * std::f64::consts::FRAC_PI_4;
                    let q = b.b.p + v(a.cos(), a.sin()) * 1.1;
                    if clear(q, R, self.hw[i].tall) && (0..6).all(|j| j == i || snapshot[j].dist(q) > 2. * R) {
                        b.dodge = (t + 0.7, q);
                        break;
                    }
                }
            }
        }
    }

    // ---- handling fuel and the tower ----
    fn work(&mut self, i: usize) {
        let (t, side) = (self.t, i / 3);
        let c = self.bots[i].choice;
        let s = &mut self.stats[side];
        s.time[c.action as usize] += DT;
        self.deeds[side].zone_seconds += if c.action == MARK && c.target == ZONE { DT } else { 0. };
        if !active(side, self.winner, t) {
            s.time_dead[c.action as usize] += DT
        }
        let hw = self.hw[i];
        // Standing without firing, climbing, guarding or waiting on purpose.
        let quiet = self.bots[i].b.pace < 0.1 && !matches!(c.action, CLIMB | BLOCK | MARK | STAGE) && self.bots[i].shots <= 0.;
        self.still[i] = if quiet { self.still[i] + DT } else { 0. };
        if quiet {
            s.still += DT;
            s.still_in[c.action as usize] += DT;
            s.longest_still = s.longest_still.max(self.still[i])
        }
        if self.bots[i].b.docked {
            return self.climb(i);
        }
        let me = self.bots[i].b.p;
        let before = self.bots[i].load.len();
        self.gather(i);
        let intake = self.bots[i].load.len() > before;
        if matches!(c.action, COLLECT | SWEEP_SCORE | SWEEP_PASS) && before < hw.hopper && me.dist(self.place(i, c)) < 1.6 {
            self.deeds[side].pickup_seconds += DT;
            self.deeds[side].pickups += (self.bots[i].load.len() - before) as u32;
        }
        match c.action {
            SCORE | SWEEP_SCORE | COLLECT if c.action != COLLECT || (hw.turret && self.physics.collect_shots && self.active(side)) => {
                let shots = self.stats[side].shots;
                self.fire_hub(i, c.action == SCORE);
                if hw.turret {
                    let s = &mut self.stats[side];
                    let fired = s.shots - shots;
                    if self.bots[i].b.pace > MOVING { s.turret_moving_shots += fired; }
                    if intake { s.turret_intake_shots += fired; }
                    if c.action == COLLECT { s.turret_collect_shots += fired; }
                }
            }
            COLLECT => {
                self.bots[i].aim = 0.;
                self.bots[i].shots = 0.;
            }
            PASS | SWEEP_PASS => self.fire_pass(i, c),
            CLIMB => {
                if self.bots[i].b.goal.is_some_and(|g| g.dist(me) < 0.15)
                    && self.bots[i].b.pace < 0.8
                    && let Some(slot) = self.slot(i)
                {
                    self.bots[i].tower = Tower::Going { from: t, start: 0, level: c.target, slot };
                    self.bots[i].b.docked = true;
                    self.deeds[side].climb_attempts[c.target as usize - 1] += 1;
                }
            }
            OUTPOST => {
                if self.bots[i].b.goal.is_some_and(|g| g.dist(me) < 0.35) {
                    let b = &mut self.bots[i];
                    b.gulp = (b.gulp + 8. * DT).min(2.);
                    while self.bots[i].gulp >= 1. && self.bots[i].load.len() < hw.hopper {
                        let Some(id) = self.balls.iter().position(|b| b.st == St::Chute(side as u8)) else { break };
                        self.balls[id].st = St::Held(i as u8);
                        self.bots[i].load.push(id as u16);
                        self.bots[i].gulp -= 1.;
                        self.stats[side].got_outpost += 1;
                    }
                    let empty = !self.balls.iter().any(|b| b.st == St::Chute(side as u8));
                    if empty || self.bots[i].load.len() >= hw.hopper {
                        self.bots[i].done = true
                    }
                }
            }
            _ => self.bots[i].shots = 0.,
        }
        // A sweep ends when full, when the cell is empty or when nothing comes in for 3 s.
        if matches!(c.action, COLLECT | SWEEP_SCORE | SWEEP_PASS) {
            let place = self.place(i, c);
            let near = me.dist(place) < 1.6;
            let idle = self.still[i];
            let gone = self.stock(i, cell(place)) == 0;
            let b = &mut self.bots[i];
            if !near {
                b.gain_at = t
            }
            let stuck = near && t - b.gain_at > 3. || idle > 1.5;
            if stuck {
                self.still[i] = 0.;
                b.skip = [(c.target, t + 5.), b.skip[0]]
            }
            if gone || stuck || c.action == COLLECT && b.load.len() >= hw.hopper {
                b.done = true
            }
        }
        if matches!(c.action, SCORE | PASS) && self.bots[i].load.is_empty() {
            self.bots[i].done = true
        }
    }
    fn gather(&mut self, i: usize) {
        let (t, side) = (self.t, i / 3);
        let hw = self.hw[i];
        let (me, dir, vel) = (self.bots[i].b.p, self.bots[i].dir, self.bots[i].b.vel);
        let act = self.bots[i].choice.action;
        let open = !matches!(act, MARK | BLOCK | CLIMB);
        if act != OUTPOST {
            let b = &mut self.bots[i];
            b.gulp = (b.gulp + hw.intake * self.physics.intake * DT).min(1.5);
        }
        let mut from = 0;
        // The box is slightly larger than what counts.
        while let Some(at) = self.floor.next(from, [me.x - 0.81, me.x + 0.81], [me.y - 0.81, me.y + 0.81]) {
            from = at + 1;
            let id = self.floor.id[at] as usize;
            let b = &mut self.balls[id];
            let d = b.p - me;
            if d.x.abs() > 0.8 || d.y.abs() > 0.8 {
                continue;
            }
            let dd = d.len();
            let (ahead, aside) = (d.dot(dir), d.cross(dir).abs());
            if open && ahead > 0. && aside < 0.4 && dd < R + 0.32 && t >= b.free && self.bots[i].gulp >= 1. && self.bots[i].load.len() < hw.hopper {
                b.st = St::Held(i as u8);
                // No box holds it any more.
                self.floor.x[at] = f64::NAN;
                b.vel = V::ZERO;
                b.passed = b.passed * (b.passed as usize == side + 1) as u8;
                self.deeds[side].pass_collected += (std::mem::take(&mut self.relayed[id]) && b.passed > 0) as u32;
                let x = rel(side, b.p).x;
                let s = &mut self.stats[side];
                if x < LINE {
                    s.got_own += 1
                } else if x > W - LINE {
                    s.got_opponent += 1
                } else {
                    s.got_neutral += 1
                }
                let bot = &mut self.bots[i];
                bot.load.push(id as u16);
                bot.gulp -= 1.;
                bot.gain_at = t;
            } else if dd < R + BALL && dd > 1e-6 {
                let n = d * (1. / dd);
                b.p = out_of_walls(v((me + n * (R + BALL)).x.clamp(BALL, W - BALL), (me + n * (R + BALL)).y.clamp(BALL, H - BALL)));
                b.vel = vel * 0.8 + n * 0.5;
                (self.floor.x[at], self.floor.y[at]) = (b.p.x, b.p.y);
            }
        }
    }
    fn fire_hub(&mut self, i: usize, aimed: bool) {
        let (t, side) = (self.t, i / 3);
        let hw = self.hw[i];
        let me = self.bots[i].b.p;
        let d = me.dist(rel(side, HUB));
        let tracks = hw.turret && self.physics.collect_shots;
        if !self.in_hub_range(i) || (!tracks && self.bots[i].load.is_empty()) || t < self.bots[i].jam_until {
            self.bots[i].aim = 0.;
            self.bots[i].shots = 0.;
            return;
        }
        let pace = self.bots[i].b.pace;
        if !hw.turret && (aimed && pace > 0.9 || !aimed && !self.faces(i, rel(side, HUB))) {
            return;
        }
        if hw.turret && !self.physics.moving_shots && pace > MOVING {
            return;
        }
        let defended = self.enemy_near(i, 2. * R + 0.03);
        let b = &mut self.bots[i];
        b.aim += DT;
        // Turrets track between pickups. Empty time never banks future shots.
        if b.load.is_empty() {
            b.shots = 0.;
            return;
        }
        if b.aim < 0.4 {
            return;
        }
        b.shots += hw.shoot * b.form * DT * if defended { self.physics.contact_rate } else { 1. };
        let mut hit = hw.hit + self.physics.hit_shift - 0.04 * (d - 2.5).max(0.);
        if pace > MOVING {
            hit *= if hw.turret { 0.93 } else { 0.75 }
        }
        hit = hit.clamp(0.02, 0.98);
        if defended {
            hit *= self.physics.contact_hit
        }
        while self.bots[i].shots >= 1. {
            self.bots[i].shots -= 1.;
            let Some(id) = self.bots[i].load.pop() else { break };
            self.stats[side].shots += 1;
            self.at_hub(side, i as u8, id as usize, me, hit);
            if self.bots[i].rng.draw() < 1. / 300. {
                self.bots[i].jam_until = t + 1.5;
                break;
            }
        }
    }
    /// A fixed shooter points over the intake, so a sweep can fire only while it drives roughly at the target.
    fn faces(&self, i: usize, to: V) -> bool {
        let b = &self.bots[i];
        b.b.pace < 0.3 || b.dir.dot((to - b.b.p).unit()) > 0.6
    }
    /// Landing that a sweeping passer would use from here.
    pub fn landing(&self, side: usize, me: V) -> Option<usize> {
        let near = |r: std::ops::Range<usize>| {
            r.map(|k| (k, me.dist(rel(side, LANDINGS[k])))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 < PASS_RANGE)
        };
        near(0..3).or(near(3..5)).map(|x| x.0)
    }
    fn fire_pass(&mut self, i: usize, c: Choice) {
        let (t, side) = (self.t, i / 3);
        let me = self.bots[i].b.p;
        let r = rel(side, me);
        let k = if c.action == PASS { Some(c.target as usize) } else { self.landing(side, me) };
        let ok = k.is_some_and(|k| {
            let d = me.dist(rel(side, LANDINGS[k]));
            (1.5..PASS_RANGE).contains(&d) && (r.x > BACK + 0.2 || c.action == PASS && r.x < LINE - R)
        });
        if !ok || self.bots[i].load.is_empty() || t < self.bots[i].jam_until {
            self.bots[i].shots = 0.;
            if c.action == PASS && self.bots[i].b.pace < 0.1 && t - self.bots[i].chosen > 2. {
                self.bots[i].done = true
            }
            return;
        }
        let k = k.unwrap();
        let to = rel(side, LANDINGS[k]);
        if !self.hw[i].turret && c.action == SWEEP_PASS && !self.faces(i, to) {
            return;
        }
        self.deeds[side].pass_seconds += DT;
        self.bots[i].shots += self.hw[i].shoot * self.bots[i].form * DT * 0.85;
        while self.bots[i].shots >= 1. {
            self.bots[i].shots -= 1.;
            let Some(id) = self.bots[i].load.pop() else { break };
            let d = me.dist(to);
            let sigma = 0.35 + 0.06 * d;
            let roll = self.physics.pass_roll;
            let g = &mut self.bots[i].rng;
            let mut n = || (g.draw() + g.draw() + g.draw() - 1.5) * 2. * sigma;
            let at = to + v(n(), n());
            let roll = roll.0 + (roll.1 - roll.0) * g.draw();
            self.balls[id as usize] = Ball {
                st: St::Air { land: t + 0.7 + 0.1 * d, to: at, kind: Kind::Loose { roll } },
                p: me,
                vel: V::ZERO,
                free: 0.,
                passed: side as u8 + 1,
            };
            self.stats[side].passes += 1;
            self.deeds[side].passes_to[k] += 1;
            self.relayed[id as usize] = true;
        }
    }
    fn climb(&mut self, i: usize) {
        let t = self.t;
        match self.bots[i].tower {
            Tower::Going { from, start, level, slot } => {
                let base = if start > 0 { self.hw[i].climb_time[start as usize - 1] } else { 0. };
                let need = (self.hw[i].climb_time[level as usize - 1] - base) * self.physics.climb_time;
                if t - from >= need {
                    let ok = self.bots[i].rng.draw() < self.hw[i].climb_ok;
                    let d = &mut self.deeds[i / 3];
                    if ok { d.climb_successes[level as usize - 1] += 1 } else { d.climb_slips += 1 }
                    self.bots[i].tower = if ok {
                        Tower::On { level, slot }
                    } else {
                        // Slipped: the last stage again.
                        Tower::Going { from: t - need + need.min(3.), start, level, slot }
                    };
                }
            }
            Tower::On { level, slot } => {
                let c = self.bots[i].choice;
                if c.action == CLIMB && c.target > level {
                    self.bots[i].tower = Tower::Going { from: t, start: level, level: c.target, slot };
                    self.deeds[i / 3].climb_attempts[c.target as usize - 1] += 1
                }
            }
            _ => {}
        }
    }

    // ---- fouls ----
    fn foul(&mut self, by: usize, points: u32) {
        self.stats[1 - by / 3].fouls_drawn += points;
        self.score[1 - by / 3] += points as i32;
    }
    fn contacts(&mut self) {
        let t = self.t;
        let mut touch = [[false; 2]; 6];
        for a in 0..6 {
            for c in 0..6 {
                if a == c {
                    continue;
                }
                let d = self.bots[a].b.p.dist(self.bots[c].b.p);
                let on = d < 2. * R + 0.03;
                let rival = a / 3 != c / 3;
                touch[a][rival as usize] |= on;
                if !rival {
                    continue;
                }
                if on {
                    // G420: `a` touches `c`, which is on its own tower in the last 30 s.
                    if t >= ENDGAME && self.bots[c].tower != Tower::Off && t - self.tower_foul[a] > 3. {
                        self.tower_foul[a] = t;
                        self.foul(a, 15);
                        if self.level(c) > 0
                            && let Tower::Going { slot, .. } | Tower::On { slot, .. } = self.bots[c].tower
                        {
                            self.bots[c].tower = Tower::On { level: 3, slot };
                            self.bots[c].choice = Choice { action: CLIMB, target: 3 };
                        }
                    }
                }
                // G418: `a` pins `c`.
                let guard = matches!(self.bots[a].choice.action, MARK | BLOCK);
                let held = on && guard && self.bots[c].wants && self.bots[c].b.pace < 0.35;
                if held {
                    self.pin[a][c] += DT;
                    self.apart[a][c] = 0.;
                    if self.pin[a][c] > 2.4 {
                        self.bots[a].flee = t + 3.3;
                    }
                    let n = self.pin_fouls[a][c];
                    if self.pin[a][c] > 3. * (n as f64 + 1.) {
                        self.pin_fouls[a][c] += 1;
                        self.stats[a / 3].pins += 1;
                        self.foul(a, if n == 0 { 5 } else { 15 });
                    }
                } else if d > 1.83 {
                    self.apart[a][c] += DT;
                    if self.apart[a][c] > 3. {
                        self.pin[a][c] = 0.;
                        self.pin_fouls[a][c] = 0
                    }
                }
            }
        }
        for (i, x) in touch.iter().enumerate() {
            self.stats[i / 3].partner_contact += x[0] as u8 as f64 * DT;
            self.stats[i / 3].contact += x[1] as u8 as f64 * DT;
        }
        // G419: a pair closes both bumps or both trenches.
        for side in 0..2 {
            let shut = |l: usize| {
                let q = rel(1 - side, v(HUB.x, LANES[l].0));
                (side * 3..side * 3 + 3).any(|i| self.bots[i].choice.action == BLOCK && self.bots[i].b.p.dist(q) < 0.6)
            };
            if shut(0) && shut(3) || shut(1) && shut(2) {
                if self.block_foul[side] <= 0. {
                    self.foul(side * 3, 15);
                    self.block_foul[side] = 3.
                }
                self.block_foul[side] -= DT
            } else {
                self.block_foul[side] = 0.
            }
        }
    }
}
/// Bumpers never completely across the centre line in AUTO (G403).
pub const AUTO_X: f64 = W / 2. + R - 0.1;
fn settle(b: &mut Bot, tall: bool, auto: bool) {
    if b.b.docked {
        return;
    }
    contain(&mut b.b.p, &mut b.b.vel, R, tall);
    if auto {
        let mut p = rel(b.b.side, b.b.p);
        if p.x > AUTO_X {
            p.x = AUTO_X;
            b.b.p = rel(b.b.side, p);
        }
    }
}
fn out_of_walls(mut p: V) -> V {
    if ball_wall(p) {
        let (a, b) = if p.x < W / 2. { (LINE, BACK) } else { (W - BACK, W - LINE) };
        p.x = if p.x < (a + b) / 2. { a } else { b }
    }
    for s in 0..2 {
        let r = if s == 0 { TOWER } else { TOWER.turn() };
        if r.has(p) {
            p.x = if s == 0 { r.b.x } else { r.a.x }
        }
    }
    p
}

/// Plays one match and returns the finished world.
pub fn play<'a>(hw: [&'a Robot; 6], seed: u32, brains: [&Brain; 2], physics: &Physics, record: bool) -> World<'a> {
    let mut w = World::new(hw, seed, physics.clone());
    if record {
        w.log = Some(vec![]);
        w.frames = Some(vec![]);
    }
    for tick in 0..(FINAL / DT).round() as usize {
        w.step(tick, brains);
    }
    w.finish();
    w
}

#[cfg(test)]
mod defense_tests {
    use super::*;

    fn setup(robot: &Robot, i: usize) -> World<'_> {
        let mut w = World::new([robot; 6], 45, Physics::default());
        w.t = 25.;
        w.bots[i].choice = Choice { action: SCORE, target: 1 };
        w.bots[i].b.p = rel(i / 3, v(R, 2.2));
        w
    }

    #[test]
    fn a_zone_guard_stays_in_the_rival_zone_and_settings_change_robots() {
        let p = Physics::with([("TRIAL26_MARK_ZONE", "1"), ("TRIAL26_SHOOT", "1.5"), ("TRIAL26_LOW", "1")].map(|(k, v)| (k.to_string(), v.to_string()))).unwrap();
        let (hw, usual) = (crate::study::lineup_in(7, &p), crate::study::lineup(7));
        assert!((0..6).all(|i| hw[i].shoot == usual[i].shoot * 1.5 && !hw[i].tall && hw[i].hopper == usual[i].hopper));
        let guard = crate::decide::Brain::Forced(MARK);
        let manual = crate::decide::Brain::Manual { passes: true };
        let mut w = World::new(hw, 7, p);
        for k in 0..1600 {
            w.step(k, [&guard, &manual]);
            // Time to get there, then none leaves the zone by its own driving.
            if k > 400 {
                for i in (0..3).filter(|&i| w.bots[i].choice.action == MARK) {
                    let g = rel(1, w.bots[i].b.goal.unwrap());
                    assert!(g.x <= LINE - R + 1e-9 && g.x >= TOWER_X, "{g:?}");
                }
            }
        }
    }

    #[test]
    fn holding_the_zone_stays_there_picks_a_rival_and_frees_a_pinned_one() {
        let robots = crate::roster();
        for side in 0..2 {
            let (i, foe) = (side * 3, (1 - side) * 3);
            let mut w = World::new([&robots[1]; 6], 45, Physics { zone_job: true, ..Physics::default() });
            w.t = 40.;
            w.bots[i].choice = Choice { action: MARK, target: ZONE };
            w.bots[i].b.p = rel(1 - side, v(3., 4.5));
            for j in 0..3 {
                w.bots[foe + j].b.p = rel(1 - side, v([8., 2.5, 2.5][j], [4., 2., 6.][j]));
            }
            // The fuller one of two at the same distance, not the nearer one outside.
            w.bots[foe + 2].b.p = rel(1 - side, v(2.5, 7.));
            w.bots[foe + 1].load.clear();
            w.drive();
            assert_eq!(w.bots[i].mark, Some(foe + 2));
            // Everybody left: it waits inside.
            for j in 0..3 { w.bots[foe + j].b.p = rel(1 - side, v(9., 2. + j as f64 * 2.)); }
            for _ in 0..40 { w.drive(); w.t += DT; }
            let x = rel(1 - side, w.bots[i].b.p).x;
            assert!(x < LINE && x > TOWER_X, "{x}");
            // At the edge it still slides along to a rival outside, and back when it has gone too far.
            w.bots[i].b.p = rel(1 - side, v(LINE - R, 2.35));
            (w.bots[i].b.vel, w.bots[i].way_until) = (V::ZERO, 0.);
            for j in 0..3 {
                w.bots[foe + j].load.clear();
                w.bots[foe + j].b.p = rel(1 - side, v(7.5 + j as f64, 1.07));
                w.bots[foe + j].b.vel = V::ZERO;
                w.bots[foe + j].react = 1e9
            }
            for _ in 0..40 { w.drive(); w.t += DT; }
            let y = rel(1 - side, w.bots[i].b.p).y;
            assert!((y - 1.07).abs() < 0.15, "{y}");
            // A pin is released from the pinned rival, and a rival on its tower is left alone.
            w.pin[i][foe] = 2.5;
            w.bots[i].flee = w.t + 3.;
            assert_eq!(w.zone_rival(i, None), Some(foe));
            w.drive();
            assert_eq!(w.bots[i].mark, None);
            for j in 0..3 { w.bots[foe + j].tower = Tower::On { level: 1, slot: j as u8 }; }
            assert_eq!(w.zone_rival(i, None), None);
            w.drive();
            assert!(w.bots[i].b.goal.unwrap().dist(rel(1 - side, ZONE_POST)) < 1e-9);
        }
    }

    #[test]
    fn the_trench_fix_ends_backing_out_and_self_made_traffic() {
        let low = &crate::roster()[1];
        for fix in [false, true] {
            let mut w = World::new([low; 6], 45, Physics { trench_fix: fix, ..Physics::default() });
            w.t = 40.;
            // Driving home and touching the outer wall inside the own trench.
            w.bots[0].b.p = v(4.6, R);
            w.bots[0].choice = Choice { action: STAGE, target: 2 };
            w.survey();
            w.drive();
            assert_eq!(w.bots[0].way.x < 4.6, fix, "{:?}", w.bots[0].way);
            let turns = if fix { TRENCH_TURNS } else { 0. };
            assert_eq!((w.busy[0][0][0], w.busy[1][0][0]), (turns + if fix { 0. } else { 0.5 }, turns + 0.5));
        }
    }

    #[test]
    fn moving_turret_collects_and_fires_in_one_tick() {
        let robots = crate::roster();
        for i in [0, 3] {
            for hw in &robots[..2] {
                let mut w = setup(hw, i);
                let side = i / 3;
                w.bots[i].choice = Choice { action: COLLECT, target: 1 };
                w.bots[i].form = 1.;
                w.bots[i].b.pace = 3.;
                w.bots[i].dir = rel_dir(side, v(0., 1.));
                for id in w.bots[i].load.drain(..) { w.balls[id as usize].st = St::Chute(side as u8); }
                for _ in 0..10 { w.floor.list(&w.balls); w.work(i); w.t += DT; }
                assert_eq!(w.stats[side].shots, 0);
                assert_eq!(w.bots[i].shots, 0.);
                w.balls[0].p = rel(side, v(R, 2.8));
                w.balls[0].st = St::Floor;
                w.floor.list(&w.balls); w.work(i);
                assert_eq!(w.stats[side].got_own, 1);
                assert_eq!(w.stats[side].turret_moving_shots, hw.turret as u32);
                assert_eq!(w.stats[side].turret_intake_shots, hw.turret as u32);
                assert_eq!(w.stats[side].shots, hw.turret as u32);
                assert_eq!(w.bots[i].load.len(), (!hw.turret) as usize);
            }
        }
    }

    #[test]
    fn turret_switches_stop_collect_and_moving_shots_separately() {
        let robots = crate::roster();
        // (moving, collect) and whether a turret fires while collecting, while driving to score and standing still.
        for (moving, collect, want) in [
            (true, true, [true, true, true]), (true, false, [false, true, true]),
            (false, true, [false, false, true]), (false, false, [false, false, true]),
        ] {
            for i in [0, 3] {
                for (k, (action, pace)) in [(COLLECT, 3.), (SCORE, 1.5), (SCORE, 0.)].into_iter().enumerate() {
                    let mut w = setup(&robots[1], i);
                    (w.physics.moving_shots, w.physics.collect_shots) = (moving, collect);
                    w.bots[i].choice = Choice { action, target: 1 };
                    w.bots[i].b.pace = pace;
                    for _ in 0..10 { w.floor.list(&w.balls); w.work(i); w.t += DT; }
                    assert_eq!(w.stats[i / 3].shots > 0, want[k], "{moving} {collect} {action}");
                }
            }
        }
    }

    #[test]
    fn whole_matches_obey_the_turret_switches_and_keep_defence() {
        use crate::study::lineup;
        let manual = Brain::Manual { passes: true };
        let total = |moving, collect| {
            let p = Physics { moving_shots: moving, collect_shots: collect, ..Physics::default() };
            assert_eq!(p.contact_hit, 0.85);
            let mut sum = [0; 3];
            for seed in 630_000..630_004 {
                let w = play(lineup(seed), seed, [&manual, &manual], &p, false);
                for s in &w.stats {
                    sum[0] += s.turret_moving_shots;
                    sum[1] += s.turret_collect_shots;
                    sum[2] += s.shots;
                }
            }
            sum
        };
        let (on, off, before) = (total(true, true), total(false, false), total(true, false));
        assert!(on[0] > 0 && on[1] > 0);
        assert!(off[0] == 0 && off[1] == 0 && off[2] > 0, "{off:?}");
        assert!(before[0] > 0 && before[1] == 0, "turrets fired on the move before the turret change: {before:?}");
    }

    #[test]
    fn settings_reach_the_match_and_defaults_change_nothing() {
        let set = |list: &[(&str, &str)]| Physics::with(list.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        assert_eq!(set(&[]).unwrap(), Physics::default());
        // The ratio gives exactly the shares that were written out before.
        assert_eq!((1. / (1. + 4.), 4. / (1. + 4.)), (0.2, 0.8));
        let usual = [("MOVING_SHOTS", "1"), ("COLLECT_SHOTS", "1"), ("BRACE_DISTANCE", "1.5"), ("BRACE_SPEED", "0.25"),
            ("BRACE_RATIO", "4"), ("CONTACT", "0.85"), ("INTAKE", "1"), ("PASS_ROLL", "1.5")];
        let other = ["0", "0", "0.5", "3", "1", "0.3", "0.5", "4"];
        let hash = |p: &Physics| {
            let bot = Brain::Coach(crate::coach::founder(crate::coach::Habits { hold: 1., space: 1. }));
            let manual = Brain::Manual { passes: true };
            // The third brain marks and passes, so that bracing and rolling fuel matter.
            [[&manual, &manual], [&manual, &Brain::Forced(MARK)], [&bot, &Brain::Forced(PASS)]].map(|b| {
                let w = play(crate::study::lineup(630_011), 630_011, b, p, false);
                (w.score, w.bots.each_ref().map(|b| (b.b.p.x.to_bits(), b.b.p.y.to_bits())))
            })
        };
        let normal = hash(&Physics::default());
        for ((k, v), o) in usual.iter().zip(other) {
            let k = format!("TRIAL26_{k}");
            assert_eq!(set(&[(&k, v)]).unwrap(), Physics::default());
            let p = set(&[(&k, o)]).unwrap();
            assert_ne!(p.name(), "normal");
            assert_ne!(hash(&p), normal, "{k} changes nothing");
            let back: Physics = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
            assert_eq!(back, p);
        }
        for bad in [("TRIAL26_BRACE", "1"), ("TRIAL26_CONTACT", "2"), ("TRIAL26_INTAKE", "NaN"), ("TRIAL26_MOVING_SHOTS", "0.5"), ("TRIAL26_INTAKE", "x")] {
            assert!(set(&[bad]).is_err(), "{bad:?}")
        }
    }

    #[test]
    fn turret_collect_respects_inactive_hub() {
        let robots = crate::roster();
        let mut w = setup(&robots[1], 0);
        w.winner = 0;
        w.t = SHIFTS + 5.;
        assert!(!w.active(0));
        w.bots[0].choice = Choice { action: COLLECT, target: 1 };
        for _ in 0..10 { w.floor.list(&w.balls); w.work(0); w.t += DT; }
        assert_eq!(w.stats[0].shots, 0);
    }

    #[test]
    fn pinned_shooters_unload_on_either_wall() {
        for robot in &crate::roster()[..2] {
            for i in [0, 3] {
                let mut w = setup(robot, i);
                let j = 3 - i;
                let start = w.bots[i].b.p;
                w.bots[j].choice = Choice { action: MARK, target: 0 };
                w.bots[j].b.p = rel(i / 3, v(3. * R, 2.2));
                assert!(w.brace(i));
                for _ in 0..20 {
                    w.floor.list(&w.balls);
                    w.drive();
                    w.floor.list(&w.balls); w.work(i);
                    w.contacts();
                    w.t += DT;
                    if w.bots[i].load.is_empty() { break }
                }
                assert_eq!(w.stats[i / 3].shots, 8);
                assert!(w.bots[i].b.p.dist(start) < 0.25);
                assert!(!w.brace(i));
            }
        }
    }

    #[test]
    fn contact_changes_accuracy_only() {
        let robots = crate::roster();
        let mut w = setup(&robots[1], 0);
        assert_eq!(w.physics.contact_hit, 0.85);
        let mut free = setup(&robots[1], 0);
        w.bots[3].b.p = v(3. * R, 2.2);
        for _ in 0..12 {
            w.fire_hub(0, true);
            free.fire_hub(0, true);
            assert_eq!(w.stats[0].shots, free.stats[0].shots);
            assert_eq!(w.bots[0].shots, free.bots[0].shots);
        }
        assert_eq!(w.stats[0].shots, 8);
    }

    #[test]
    fn enemy_contact_multiplies_the_final_hit_chance_once() {
        let robots = crate::roster();
        let mut w = setup(&robots[1], 0);
        w.bots[0].b.p = v(2.5, HUB.y);
        w.bots[0].form = 1.;
        // Two defenders must not stack. Release must clear the penalty immediately.
        for defended in [true, false] {
            for j in [3, 4] {
                let dy = if j == 3 { 1. } else { -1. };
                w.bots[j].b.p = v(2.5, HUB.y + dy * if defended { 2. * R } else { 2. });
            }
            let chance = robots[1].hit * if defended { 0.85 } else { 1. };
            for seed in 1..=256 {
                let mut rng = mix(seed, 98);
                w.bots[0].rng = rng;
                w.bots[0].aim = 1.;
                w.bots[0].shots = 0.;
                w.bots[0].jam_until = 0.;
                w.bots[0].load = vec![0];
                w.fire_hub(0, true);
                assert_eq!(matches!(w.balls[0].st, St::Air { kind: Kind::Hit { .. }, .. }), rng.draw() < chance);
            }
        }
    }

    #[test]
    fn brace_requires_scoring_intent_range_and_enemy_pressure() {
        let robots = crate::roster();
        let mut w = setup(&robots[0], 0);
        w.bots[1].b.p = v(3. * R, 2.2);
        assert!(!w.brace(0));
        w.bots[3].b.p = v(R, 3.2);
        w.bots[0].choice.action = SWEEP_SCORE;
        assert!(w.brace(0));
        w.bots[0].choice.action = COLLECT;
        assert!(!w.brace(0));
        w.bots[0].choice.action = SCORE;
        w.bots[0].b.p = v(6., 3.);
        w.bots[3].b.p = v(7., 3.);
        assert!(!w.brace(0));
        for _ in 0..12 { w.fire_hub(0, true); }
        assert_eq!(w.stats[0].shots, 0);
    }
}
