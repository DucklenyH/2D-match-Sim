use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sim_core::{
    traffic::{Driver, steer},
    *,
};
use std::{array::from_fn, sync::OnceLock};
mod controller;
mod motion;
mod plans;
mod replay;
mod rules;
#[cfg(test)]
mod tests;
pub use plans::Plan;
use plans::*;
pub struct Crystal;
const W: f64 = 16.512;
const H: f64 = 8.211;
const DT: f64 = 0.05;
const CAVE: V = v(4.128, 4.106);
const CL: V = v(0., 2.664);
const MINE: V = v(W - 1.22, 7.28);
const GEM: V = v(4.165, 4.106);
const JEWEL: V = v(W / 2., H / 2.);
const PASS: V = v(2.6, 4.106);
const COLORS: [&str; 4] = ["orange", "yellow", "green", "purple"];
const POLES: [V; 12] = [
    v(4.347, 3.887),
    v(3.909, 3.887),
    v(4.347, 4.324),
    v(3.909, 4.324),
    v(4.891, 4.422),
    v(4.891, 3.790),
    v(4.444, 3.343),
    v(3.812, 3.343),
    v(3.812, 4.868),
    v(4.444, 4.868),
    v(3.365, 4.422),
    v(3.365, 3.790),
];
const COLOR: [usize; 12] = [0, 3, 1, 2, 0, 3, 1, 2, 1, 2, 3, 0];
fn world(p: V, s: usize) -> V {
    if s == 0 { p } else { v(W - p.x, p.y) }
}
fn pole(k: usize, s: usize) -> V {
    let p = POLES[k];
    if s == 0 { p } else { v(W - p.x, H - p.y) }
}
fn level(k: usize) -> usize {
    if k < 4 { 2 } else { 1 }
}
fn rung(k: usize, s: usize, high: bool) -> V {
    world(v([2.15, 3.25, 4.35][k], if high { 1.9 } else { 0.78 }), s)
}
fn staged(id: usize) -> V {
    if id < 8 {
        world(v(1.588, [2.065, 3.669, 5.273, 6.877][id % 4]), id / 4)
    } else {
        v(
            W / 2.,
            [0.677, 1.566, 2.455, 3.344, 4.868, 5.757, 6.646, 7.535][id - 8],
        )
    }
}
fn team(s: usize) -> std::ops::Range<usize> {
    3 * s..3 * s + 3
}
fn region(p: V, s: usize) -> usize {
    let x = world(p, s).x;
    if x < 5.326 {
        0
    } else if x <= W - 5.326 {
        1
    } else {
        2
    }
}
fn flag(b: bool) -> f64 {
    b as u8 as f64
}
fn field() -> &'static Field {
    static FIELD: OnceLock<Field> = OnceLock::new();
    FIELD.get_or_init(|| {
        let mut solids = vec![];
        for s in 0..2 {
            for (p, r) in [
                (CAVE, 1.10),
                (v(1.568, 1.26), 0.16),
                (v(4.93, 1.26), 0.16),
                (v(W - 0.55, 7.72), 0.42),
                (v(W - 1.15, 8.02), 0.25),
            ] {
                solids.push(Circle { p: world(p, s), r })
            }
        }
        Field {
            size: v(W, H),
            solids,
        }
    })
}
fn graph(radius: f64) -> &'static Graph {
    static CACHE: [OnceLock<Graph>; 12] = [const { OnceLock::new() }; 12];
    let key = (radius * 20.).ceil() as usize;
    CACHE[key].get_or_init(|| Graph::new(field(), key as f64 / 20. + 0.02))
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Robot {
    pub name: String,
    size: f64,
    height: f64,
    speed: f64,
    acceleration: f64,
    skill: f64,
    capacity: u8,
    preload: u8,
    preload_color: String,
    auto: bool,
    auto_plan: String,
    intake: f64,
    mine_time: f64,
    place_time: f64,
    throughput: f64,
    accuracy: f64,
    place_accuracy: f64,
    alignment: f64,
    shot_range: f64,
    pass_accuracy: f64,
    max_cave_level: usize,
    gemstone_time: f64,
    gemstone_chance: f64,
    dock_time: f64,
    dock_chance: f64,
    failure: f64,
    recovery: f64,
    return_at: f64,
    endgame: String,
    role: String,
    tier: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    crystal_tuning: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    learned_crystal_policy: Option<Policy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    alliance_plan: Option<Plan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_path: Option<Vec<Command>>,
}
impl Robot {
    fn cruise(&self) -> f64 {
        (self.speed * self.skill).max(0.3)
    }
    fn climbs(&self) -> bool {
        self.endgame != "None" && self.dock_chance > 0.
    }
    fn gem(&self) -> bool {
        self.gemstone_chance > 0. && self.gemstone_time > 0.
    }
    fn shot(&self, d: f64) -> f64 {
        if d > self.shot_range + 0.01 || self.shot_range == 0. {
            0.
        } else {
            self.accuracy * (1. - 0.2 * (d / self.shot_range).powi(2))
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Policy {
    version: u8,
    episodes: u32,
    interval: f64,
    adviser: Value,
    weights: Vec<f64>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Command {
    Wait { seconds: f64 },
    Move { x: f64, y: f64 },
    Cave,
    Classifier,
    Wing { slot: usize },
    Midline { slot: usize },
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[repr(usize)]
enum Act {
    Load,
    Wing,
    Mid,
    Steal,
    Upper,
    Lower,
    Shoot,
    Ferry,
    Mark,
    Choke,
    Stone,
    Guard,
    Climb,
    #[default]
    NoneYet,
}
use Act::*;
const ACTIONS: [Act; 13] = [
    Load, Wing, Mid, Steal, Upper, Lower, Shoot, Ferry, Mark, Choke, Stone, Guard, Climb,
];
const LABELS: [&str; 14] = [
    "Collect mine",
    "Collect wing",
    "Collect midline",
    "Steal crystal",
    "Cave L2",
    "Cave L1",
    "Classifier",
    "Ferry",
    "Defend scorer",
    "Defend mine",
    "Score gemstone",
    "Defend jewelry",
    "Climb",
    "",
];
#[derive(Clone, Copy, Default)]
struct Bot {
    body: Body,
    load: Option<usize>,
    stone: bool,
    scored_stone: bool,
    action: &'static str,
    act: Act,
    next: f64,
    elapsed: f64,
    cmd: usize,
    checked: bool,
    pole: Option<usize>,
    rung: Option<usize>,
    spot: Option<V>,
    lane: Option<usize>,
    target: Option<usize>,
    mark: Option<usize>,
    backoff: f64,
    next_mark: f64,
    replan: f64,
    bumped: f64,
    blocked: Option<f64>,
    shadow: [f64; 6],
    stall: V,
    stalled: f64,
    sidestep: f64,
    dir: f64,
    shot: Random,
    luck: Random,
    fails: f64,
    left: bool,
    crossed: bool,
    points: i32,
    auto: i32,
    scored: u32,
    collected: u32,
    missed: u32,
    passed: u32,
    stolen: u32,
    fouls: u32,
    cave: [u32; 2],
    classifier: u32,
}
impl Bot {
    fn p(&self) -> V {
        self.body.p
    }
    fn defending(&self) -> bool {
        matches!(self.act, Mark | Choke | Guard)
    }
    fn reset(&mut self) {
        self.elapsed = 0.;
        self.body.staged = false;
        self.pole = None;
        self.spot = None;
    }
    fn advance_work(&mut self, t: f64) {
        self.body.staged = true;
        self.elapsed = if t - self.bumped < DT * 1.5 {
            (self.elapsed - DT).max(0.)
        } else {
            self.elapsed + DT
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Piece {
    id: usize,
    p: V,
    color: usize,
    staged: bool,
}
#[derive(Clone, Copy)]
struct Flight {
    piece: Piece,
    i: usize,
    aim: V,
    start: f64,
    land: f64,
    pass: bool,
    hit: bool,
}
#[derive(Default, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Counts {
    auto_l2: i32,
    auto_l1: i32,
    auto_classifier: i32,
    cave_l2: i32,
    cave_l1: i32,
    classifier: i32,
    gemstone: i32,
}
#[derive(Default, Copy, Clone)]
struct Side {
    stock: [i32; 4],
    poles: [i32; 12],
    matched: [i32; 12],
    score: i32,
    leave: i32,
    auto: i32,
    tele: i32,
    credit: i32,
    climbed: i32,
    class: i32,
    c: Counts,
    stone: &'static str,
    gem: V,
}
#[derive(Clone, Copy, Default)]
struct Link {
    called: f64,
    pin: [f64; 2],
    last: [f64; 2],
    quiet: f64,
}
pub struct State<'a> {
    decisions: [[u32; 13]; 6],
    robots: [&'a Robot; 6],
    bots: [Bot; 6],
    sides: [Side; 2],
    teams: [Team; 2],
    paths: [Route; 6],
    graphs: [&'static Graph; 6],
    mines: [[V; 3]; 6],
    targets: [[V; 4]; 6],
    schedule: [Vec<Command>; 6],
    history: [[(V, V, bool, bool); 6]; 5],
    frame: usize,
    floor: Vec<Piece>,
    air: Vec<Flight>,
    chute: Vec<(f64, usize, usize)>,
    ids: usize,
    out: i32,
    links: [[Link; 6]; 6],
    t: f64,
    order: Random,
    referee: Random,
    winner: Option<usize>,
    record: bool,
    events: Vec<Value>,
}
impl<'a> State<'a> {
    fn new(robots: [&'a Robot; 6], seed: u32, record: bool) -> Self {
        let mut sides = from_fn(|s| Side {
            stock: [12; 4],
            stone: "peg",
            gem: world(GEM, s),
            ..Default::default()
        });
        let bots = from_fn(|i| {
            let r = robots[i];
            let s = i / 3;
            let p = world(v(4.126, [2.05, 5.95, 7.25][i % 3]), s);
            let load = (r.preload == 1).then(|| {
                let c = COLORS
                    .iter()
                    .position(|&c| c == r.preload_color)
                    .unwrap_or(i % 3);
                sides[s].stock[c] -= 1;
                c
            });
            let random = |k: u32| Random(seed ^ ((i as u32 * 7 + k).wrapping_mul(0x9e3779b9)));
            let mut repair = random(1);
            let fails = if repair.draw() < r.failure {
                18. + repair.draw() * 120.
            } else {
                f64::INFINITY
            };
            Bot {
                body: Body {
                    p,
                    r: r.size * 0.5,
                    side: s,
                    angle: s as f64 * std::f64::consts::PI,
                    speed: r.cruise(),
                    accel: r.acceleration,
                    ..Default::default()
                },
                action: "Ready",
                stall: p,
                bumped: -9.,
                load,
                shot: random(2),
                luck: random(3),
                fails,
                ..Default::default()
            }
        });
        let mut floor = Vec::with_capacity(112);
        for id in 0..16 {
            floor.push(Piece {
                id,
                p: staged(id),
                color: if id < 8 {
                    [3, 2, 0, 1][id % 4]
                } else {
                    [1, 2, 0, 3, 3, 0, 2, 1][id - 8]
                },
                staged: true,
            })
        }
        Self {
            decisions: [[0; 13]; 6],
            robots,
            bots,
            sides,
            teams: from_fn(|s| Team::new(from_fn(|k| robots[s * 3 + k]))),
            paths: from_fn(|_| Route::default()),
            graphs: from_fn(|i| graph(bots[i].body.r)),
            mines: from_fn(|i| motion::mines(bots[i].body.r, i / 3)),
            targets: from_fn(|i| motion::targets(robots[i], i / 3)),
            schedule: plans::schedule(robots),
            history: Default::default(),
            frame: 0,
            floor,
            air: Vec::with_capacity(32),
            chute: Vec::with_capacity(32),
            ids: 16,
            out: 0,
            links: [[Link {
                called: -99.,
                ..Default::default()
            }; 6]; 6],
            t: 0.,
            order: Random(seed ^ 0x72b94a2d),
            referee: Random(seed ^ 0x1d872b41),
            winner: None,
            record,
            events: vec![],
        }
    }
    fn emit(&mut self, i: usize, msg: &str) {
        if self.record {
            self.events
                .push(json!({"i":i,"msg":msg,"tick":(self.t*10.).round() as usize}))
        }
    }
}
