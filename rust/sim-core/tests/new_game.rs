//! A complete small game to copy: `rust/<game>/src/lib.rs` can start as this file.
//! Robots fetch pieces at the far end and score them in a low or a high goal.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sim_core::{
    traffic::{Driver, steer},
    *,
};
use std::{array::from_fn, sync::OnceLock};

// ---- Field. Red's coordinates, in metres. `world` mirrors them for blue.
const W: f64 = 16.;
const H: f64 = 8.;
/// Seconds per step. The page expects 0.05: it shows every second step as 0.1 s.
const DT: f64 = 0.05;
/// One working spot for each partner, further apart than two robot radii.
const SOURCE: [V; 3] = [v(14.8, 4.8), v(14.8, 5.8), v(14.8, 6.8)];
const LOW: [V; 3] = [v(1.2, 1.2), v(1.2, 2.2), v(1.2, 3.2)];
const HIGH: [V; 3] = [v(4., 1.2), v(4., 2.2), v(4., 3.2)];

fn world(p: V, side: usize) -> V {
    if side == 0 { p } else { v(W - p.x, p.y) }
}
fn field() -> &'static Field {
    static FIELD: OnceLock<Field> = OnceLock::new();
    FIELD.get_or_init(|| Field {
        size: v(W, H),
        solids: (0..2)
            .map(|s| Circle {
                p: world(v(6.5, 4.), s),
                r: 0.6,
            })
            .collect(),
    })
}
/// Routes for one robot radius, computed once per program. Radii are rounded up to 5 cm.
fn graph(radius: f64) -> &'static Graph {
    static CACHE: [OnceLock<Graph>; 13] = [const { OnceLock::new() }; 13];
    let k = (radius * 20.).ceil() as usize;
    CACHE[k].get_or_init(|| Graph::new(field(), k as f64 / 20. + 0.02))
}

// ---- What a robot and a plan are. Both are saved as JSON and edited on the page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Robot {
    name: String,
    tier: String,
    size: f64,
    speed: f64,
    acceleration: f64,
    handling: f64,
    accuracy: f64,
    /// Learned: from which chance of a hit on the high goal is worth trying.
    #[serde(skip_serializing_if = "Option::is_none")]
    threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plan: Option<Plan>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Job {
    Flex,
    Low,
    High,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    jobs: [Job; 3],
}

// ---- One match.
#[derive(Clone, Copy, Default, PartialEq)]
enum Act {
    #[default]
    Fetch,
    Low,
    High,
}
const LABELS: [&str; 3] = ["Fetch", "Low goal", "High goal"];
#[derive(Clone, Copy, Default)]
struct Bot {
    body: Body,
    path: Route,
    act: Act,
    load: bool,
    work: f64,
    points: i32,
    collected: u32,
    scored: u32,
    missed: u32,
    luck: Random,
}
#[derive(Clone, Copy, Default)]
struct Side {
    auto: i32,
    low: i32,
    high: i32,
}
impl Side {
    fn total(self) -> i32 {
        self.auto + self.low + self.high
    }
}
pub struct State<'a> {
    robots: [&'a Robot; 6],
    bots: [Bot; 6],
    sides: [Side; 2],
    decisions: [[u32; 3]; 6],
    record: bool,
    events: Vec<Value>,
}
impl State<'_> {
    fn decide(&mut self, i: usize) {
        let r = self.robots[i];
        let b = &mut self.bots[i];
        b.act = if !b.load {
            Act::Fetch
        } else {
            match r.plan.map_or(Job::Flex, |p| p.jobs[i % 3]) {
                Job::Low => Act::Low,
                Job::High => Act::High,
                Job::Flex if r.accuracy * 0.8 >= r.threshold.unwrap_or(0.4) => Act::High,
                Job::Flex => Act::Low,
            }
        };
        let spots = [SOURCE, LOW, HIGH][b.act as usize];
        let goal = world(spots[i % 3], i / 3);
        b.body.goal = Some(goal);
        b.work = 0.;
        graph(b.body.r).route(b.body.p, goal, &mut b.path);
        self.decisions[i][b.act as usize] += 1;
    }
    /// Set the wanted velocity, or work when the robot stands on its spot.
    fn act(&mut self, i: usize, tick: usize) {
        let r = self.robots[i];
        let b = &mut self.bots[i];
        let delta = b.path.point(graph(b.body.r), b.body.p) - b.body.p;
        let left = delta.len() + b.path.remaining();
        b.body.driving = left > 0.2;
        if b.body.driving {
            b.work = 0.;
            let speed = b.body.speed.min((1.6 * b.body.accel * left).sqrt());
            b.body.want = delta.unit() * speed;
            return;
        }
        b.body.want = V::ZERO;
        b.work += DT;
        if b.work < r.handling {
            return;
        }
        if b.act == Act::Fetch {
            b.load = true;
            b.collected += 1
        } else {
            b.load = false;
            let high = b.act == Act::High;
            if b.luck.draw() < r.accuracy * if high { 0.8 } else { 1. } {
                let auto = tick < Shuttle::AUTO_STEPS;
                let side = &mut self.sides[i / 3];
                let points = if high { 3 } else { 1 } * if auto { 2 } else { 1 };
                *match (auto, high) {
                    (true, _) => &mut side.auto,
                    (_, true) => &mut side.high,
                    _ => &mut side.low,
                } += points;
                b.points += points;
                b.scored += 1;
                if self.record {
                    let msg = format!("{} +{points}", LABELS[b.act as usize]);
                    self.events
                        .push(json!({"i": i, "msg": msg, "tick": tick / 2 + 1}))
                }
            } else {
                b.missed += 1
            }
        }
        self.decide(i)
    }
    /// Steer everybody from one snapshot, then move, then settle contacts.
    fn drive(&mut self) {
        let field = field();
        let seen = self.bots.map(|b| b.body);
        for i in 0..6 {
            let view: [Driver; 6] = from_fn(|j| {
                let mut b = seen[j];
                let partner = i / 3 == j / 3;
                if !partner || !b.driving {
                    // A driver sees where an opponent moves, not where it wants to go.
                    b.goal = None
                }
                Driver {
                    b,
                    fixed: !b.driving && b.pace < 0.3,
                    guessed: !partner,
                    ..Default::default()
                }
            });
            let b = &mut self.bots[i].body;
            if b.driving {
                b.want = steer(i, &view, field, DT, 0.15)
            }
            b.advance(DT, self.record);
            field.contain(b)
        }
        for j in 1..6 {
            let (left, right) = self.bots.split_at_mut(j);
            for a in left {
                field.resolve(&mut a.body, &mut right[0].body, 0.6);
            }
        }
    }
    fn bots_json(&self) -> Vec<Value> {
        self.bots
            .iter()
            .map(|b| {
                let label = LABELS[b.act as usize];
                json!({"x": b.body.p.x, "y": b.body.p.y, "angle": b.body.angle, "v": b.body.pace,
                    "load": b.load as u8, "action": label, "intent": label, "points": b.points,
                    "collected": b.collected, "scored": b.scored, "missed": b.missed,
                    "passed": 0, "fouls": 0})
            })
            .collect()
    }
}
impl Match for State<'_> {
    fn step(&mut self, tick: usize) {
        // Take turns going first, so that no colour is always served first.
        for k in 0..6 {
            self.act(if tick.is_multiple_of(2) { k } else { 5 - k }, tick)
        }
        self.drive()
    }
    fn decisions(&self, slot: usize) -> &[u32] {
        &self.decisions[slot]
    }
    fn score(&self) -> [i32; 2] {
        self.sides.map(Side::total)
    }
    fn observation(&self) -> [Observation; 6] {
        self.bots.map(|b| Observation {
            p: b.body.p,
            radius: b.body.r,
            docked: false,
            defending: false,
            progress: (b.collected + b.scored + b.missed) as u64,
        })
    }
    fn frame(&self) -> Value {
        json!({"score": self.score(), "bots": self.bots_json()})
    }
    fn finish(&self) -> Value {
        let results = self
            .sides
            .map(|s| json!({"total": s.total(), "auto": s.auto, "low": s.low, "high": s.high}));
        json!({"score": self.score(), "results": results, "bonus": [false, false],
            "bots": self.bots_json(), "events": self.events, "inventory": {}})
    }
}

// ---- The game as the trainer, the commands and the server see it.
pub struct Shuttle;
impl Game for Shuttle {
    type Robot = Robot;
    type Plan = Plan;
    type State<'a> = State<'a>;
    const VERSION: u32 = 1;
    const STEPS: usize = 3000;
    const AUTO_STEPS: usize = 300;
    fn start(robots: [&Robot; 6], seed: u32, record: bool) -> State<'_> {
        let bots = from_fn(|i| {
            let r = robots[i];
            Bot {
                body: Body {
                    p: world(v(2.6, [1.2, 2.2, 3.2][i % 3]), i / 3),
                    r: r.size / 2.,
                    speed: r.speed,
                    accel: r.acceleration,
                    side: i / 3,
                    angle: (i / 3) as f64 * std::f64::consts::PI,
                    ..Default::default()
                },
                load: true,
                // Give each robot its own dice, or one change alters everybody's luck.
                luck: Random(seed ^ (i as u32 + 1).wrapping_mul(0x9e3779b9)),
                ..Default::default()
            }
        });
        let mut state = State {
            robots,
            bots,
            sides: Default::default(),
            decisions: Default::default(),
            record,
            events: vec![],
        };
        for i in 0..6 {
            state.decide(i)
        }
        state
    }
    fn presets() -> Vec<Robot> {
        [
            ("Swift", "Elite", 5., 0.92),
            ("Steady", "Elite", 4.6, 0.96),
            ("Helper", "Third", 3.8, 0.75),
            ("Rocket", "Strong", 5.2, 0.85),
            ("Marksman", "Elite", 4.4, 0.97),
            ("Rookie", "Third", 3.6, 0.8),
        ]
        .map(|(name, tier, speed, accuracy)| Robot {
            name: name.into(),
            tier: tier.into(),
            size: 0.8,
            speed,
            acceleration: 7.,
            handling: 0.8,
            accuracy,
            threshold: None,
            plan: None,
        })
        .into()
    }
    fn project() -> Value {
        json!({"game": {"version": Self::VERSION, "name": "SHUTTLE", "width": W, "height": H,
            "auto": 15, "teleop": 135, "endgame": 0}, "seed": 42, "robots": Self::presets()})
    }
    fn validate(r: &Robot) -> Result<(), String> {
        if r.name.trim().is_empty() || !["Elite", "Strong", "Third"].contains(&r.tier.as_str()) {
            return Err("Invalid name or tier".into());
        }
        for (name, x, low, high) in [
            ("size", r.size, 0.5, 0.85),
            ("speed", r.speed, 1., 6.),
            ("acceleration", r.acceleration, 1., 12.),
            ("handling", r.handling, 0.1, 5.),
            ("accuracy", r.accuracy, 0., 1.),
            ("threshold", r.threshold.unwrap_or(0.), 0., 1.),
        ] {
            if !(low..=high).contains(&x) {
                return Err(format!("{name} must be {low} to {high}"));
            }
        }
        match &r.plan {
            Some(p) if !Self::valid_plan(p) => Err("Invalid plan".into()),
            _ => Ok(()),
        }
    }
    fn describe(r: &Robot) -> String {
        format!("{} · {:.1} m/s", r.tier, r.speed)
    }
    fn name(r: &Robot) -> &str {
        &r.name
    }
    fn legal(team: [&Robot; 3]) -> bool {
        team.iter().filter(|r| r.tier == "Third").count() == 1
    }
    fn plans() -> Vec<Plan> {
        vec![
            Plan {
                jobs: [Job::Flex; 3],
            },
            Plan {
                jobs: [Job::High, Job::High, Job::Low],
            },
        ]
    }
    fn valid_plan(_: &Plan) -> bool {
        true
    }
    fn mutate_plan(p: &Plan, other: &Plan, rng: &mut Random) -> Plan {
        let mut p = *p;
        let k = rng.index(3);
        p.jobs[k] = if rng.draw() < 0.25 {
            other.jobs[k]
        } else {
            [Job::Flex, Job::Low, Job::High][rng.index(3)]
        };
        p
    }
    fn describe_plan(p: &Plan) -> String {
        format!("{:?} + {:?} + {:?}", p.jobs[0], p.jobs[1], p.jobs[2])
    }
    fn assign(r: &mut Robot, p: &Plan) {
        r.plan = Some(*p)
    }
    fn baseline(r: &mut Robot) {
        r.threshold = None
    }
    fn action_count() -> usize {
        LABELS.len()
    }
    fn mutate(r: &mut Robot, donor: &Robot, _generation: u32, rng: &mut Random) {
        let copied = if rng.draw() < 0.25 {
            donor.threshold
        } else {
            r.threshold
        };
        let old = copied.unwrap_or(0.4);
        r.threshold = Some((old + (rng.draw() - 0.5) * 0.4).clamp(0., 1.))
    }
}

// ---- Tests that every game needs. Add one for each action, bonus and foul.
#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::training::Training;

    fn game(robots: &[Robot], ids: [usize; 6], seed: u32, mode: Mode) -> Outcome {
        play::<Shuttle>(ids.map(|i| &robots[i]), seed, mode)
    }
    #[test]
    fn same_seed_same_match_recorded_or_not() {
        let pool = Shuttle::presets();
        for seed in 0..5 {
            let ids = [0, 1, 2, 3, 4, 5];
            let [a, b] = [Mode::Summary, Mode::Replay].map(|m| game(&pool, ids, seed, m));
            assert_eq!(a.data["results"], b.data["results"]);
            assert_eq!(a.score, game(&pool, ids, seed, Mode::Train).score);
            assert!(a.score[0] > 20 && a.score[1] > 20, "{:?}", a.score);
            let frames = b.data["frames"].as_array().unwrap();
            assert_eq!(frames.len(), Shuttle::STEPS / 2 + 1);
            assert_eq!(frames.last().unwrap()["score"], json!(b.score))
        }
    }
    #[test]
    fn colours_are_equal() {
        let pool = Shuttle::presets();
        let gaps: Vec<f64> = (0..60)
            .map(|seed| {
                let [a, b] = [[0, 1, 2, 3, 4, 5], [3, 4, 5, 0, 1, 2]]
                    .map(|ids| game(&pool, ids, seed, Mode::Train).score);
                f64::from(a[0] - a[1] + b[0] - b[1])
            })
            .collect();
        let n = gaps.len() as f64;
        let mean = gaps.iter().sum::<f64>() / n;
        let se = (gaps.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n / (n - 1.)).sqrt();
        assert!(mean.abs() < 2.5 * se, "red gains {mean} ± {se}")
    }
    #[test]
    fn robots_keep_out_of_each_others_way() {
        let c = game(&Shuttle::presets(), [0, 1, 2, 3, 4, 5], 1, Mode::Contact).contacts;
        assert!(c.partner * 50 < c.ticks, "{c:?}");
        assert!(c.longest < 150, "{c:?}")
    }
    #[test]
    fn mutations_are_legal_and_training_runs() {
        let mut pool = Shuttle::presets();
        assert!((0..2).all(|s| Shuttle::legal(from_fn(|k| &pool[3 * s + k]))));
        let mut rng = Random(1);
        for n in 0..500 {
            let donor = pool[rng.index(6)].clone();
            Shuttle::mutate(&mut pool[n % 6], &donor, n as u32, &mut rng);
            Shuttle::validate(&pool[n % 6]).unwrap();
            let copy: Robot = serde_json::from_value(json!(pool[n % 6])).unwrap();
            assert_eq!(copy, pool[n % 6])
        }
        let mut run = Training::<Shuttle>::new::<Shuttle>(Shuttle::presets(), true).unwrap();
        // The last robot, then the first plan test.
        run.stage = 5;
        for _ in 0..2 {
            run.advance::<Shuttle>().unwrap()
        }
        assert!(run.matches > 0)
    }
}
