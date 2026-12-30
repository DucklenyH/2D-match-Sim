//! The trainer with a game that costs microseconds, so whole runs fit in a test.
//! `start` panics on an illegal robot, plan or alliance, which covers every match.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sim_core::{training::Run, *};
use std::{fs, path::PathBuf};

struct Toy;
#[derive(Clone, Serialize, Deserialize)]
struct Robot {
    name: String,
    third: bool,
    skill: f64,
    policy: f64,
    plan: Option<i32>,
}
struct State {
    score: [i32; 2],
    chance: [f64; 6],
    rng: Random,
}
impl Match for State {
    fn step(&mut self, _: usize) {
        for i in 0..6 {
            self.score[i / 3] += i32::from(self.rng.draw() < self.chance[i])
        }
    }
    fn decisions(&self, _: usize) -> &[u32] {
        &[1, 2]
    }
    fn frame(&self) -> Value {
        json!({"score": self.score})
    }
    fn observation(&self) -> [Observation; 6] {
        Default::default()
    }
    fn score(&self) -> [i32; 2] {
        self.score
    }
    fn finish(&self) -> Value {
        json!({"score": self.score})
    }
}
impl Game for Toy {
    type Robot = Robot;
    type Plan = i32;
    type State<'a> = State;
    const VERSION: u32 = 1;
    const STEPS: usize = 40;
    const AUTO_STEPS: usize = 10;
    fn start(robots: [&Robot; 6], seed: u32, _: bool) -> State {
        for (s, team) in robots.chunks(3).enumerate() {
            assert!(Self::legal([team[0], team[1], team[2]]), "alliance {s}");
            assert!(team.iter().all(|r| r.plan == team[0].plan), "mixed plans")
        }
        State {
            score: [0; 2],
            chance: robots.map(|r| {
                Self::validate(r).unwrap();
                r.skill * (0.4 + 0.3 * r.policy + 0.03 * r.plan.unwrap() as f64)
            }),
            rng: Random(seed),
        }
    }
    fn presets() -> Vec<Robot> {
        (0..7)
            .map(|k| Robot {
                name: format!("Robot {k}"),
                third: k >= 4,
                skill: if k < 4 { 0.9 } else { 0.5 },
                policy: 0.,
                plan: None,
            })
            .collect()
    }
    fn project() -> Value {
        Value::Null
    }
    fn validate(r: &Robot) -> Result<(), String> {
        if (0.0..=1.).contains(&r.policy) {
            Ok(())
        } else {
            Err("Bad policy".into())
        }
    }
    fn describe(r: &Robot) -> String {
        r.name.clone()
    }
    fn legal(team: [&Robot; 3]) -> bool {
        team.iter().filter(|r| r.third).count() == 1
    }
    fn plans() -> Vec<i32> {
        vec![0, 2]
    }
    fn valid_plan(p: &i32) -> bool {
        (0..=5).contains(p)
    }
    // One in seven results is invalid. The trainer has to throw those away.
    fn mutate_plan(_: &i32, _: &i32, rng: &mut Random) -> i32 {
        rng.index(7) as i32
    }
    fn describe_plan(p: &i32) -> String {
        p.to_string()
    }
    fn assign(r: &mut Robot, p: &i32) {
        assert!(Self::valid_plan(p));
        r.plan = Some(*p)
    }
    fn baseline(r: &mut Robot) {
        r.policy = 0.
    }
    fn name(r: &Robot) -> &str {
        &r.name
    }
    fn action_count() -> usize {
        2
    }
    fn mutate(r: &mut Robot, _: &Robot, _: u32, rng: &mut Random) {
        r.policy = (r.policy + rng.draw() * 0.6 - 0.2).clamp(0., 1.)
    }
}
type Session = Run<Robot, i32>;
fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    dir
}
/// Everything in the checkpoint except the run's name and the time of saving.
fn state(run: &Session) -> Value {
    let mut value = serde_json::to_value(run).unwrap();
    for key in ["id", "saved"] {
        value.as_object_mut().unwrap().remove(key);
    }
    value
}

#[test]
fn a_resumed_run_equals_an_uninterrupted_one() {
    let (whole, broken) = (folder("whole"), folder("broken"));
    let mut a = Session::new::<Toy>(Toy::presets(), true).unwrap();
    let mut b = Session::new::<Toy>(Toy::presets(), true).unwrap();
    a.save(&whole).unwrap();
    b.save(&broken).unwrap();
    // Far enough to include championships and new champions.
    while a.generation < 21 {
        a.advance::<Toy>().unwrap();
        b.advance::<Toy>().unwrap();
        b.save(&broken).unwrap();
        b = Session::load::<Toy>(&broken).unwrap();
        assert_eq!(state(&a), state(&b), "{} {}", a.generation, a.stage)
    }
    let status = a.status::<Toy>(false);
    assert_eq!(status["hall"]["checks"], 2);
    assert!(status["hall"]["champion"].as_u64() > Some(0));
    assert!(status["plans"]["stats"]["accepted"].as_u64() > Some(0));
    // The robots learned what helps, and the hardware stayed the same.
    for (r, start) in a.roster().iter().zip(Toy::presets()) {
        assert!(r.policy > 0.5, "{} has policy {}", r.name, r.policy);
        assert_eq!((r.skill, r.third), (start.skill, start.third))
    }
    // Every finished generation can be replayed.
    for n in 0..=21 {
        assert!(broken.join(&b.id).join(format!("{n}.json")).exists())
    }
}

#[test]
fn rosters_without_legal_alliances_are_refused() {
    let presets = Toy::presets();
    for bad in [&presets[..0], &presets[..4], &presets[4..], &presets[..5]] {
        assert!(Session::new::<Toy>(bad.to_vec(), true).is_err())
    }
    assert!(Session::new::<Toy>(presets[..6].to_vec(), true).is_ok())
}

#[test]
fn damaged_checkpoints_are_refused() {
    let dir = folder("damaged");
    let mut run = Session::new::<Toy>(Toy::presets(), true).unwrap();
    run.save(&dir).unwrap();
    let path = dir.join("checkpoint.json");
    let good: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(Session::load::<Toy>(&dir).is_ok());
    for (key, value) in [
        ("version", json!(2)),
        ("stage", json!(99)),
        ("current", json!(99)),
        ("id", json!("../elsewhere")),
        ("entries", json!([])),
    ] {
        let mut bad = good.clone();
        bad[key] = value;
        fs::write(&path, bad.to_string()).unwrap();
        assert!(Session::load::<Toy>(&dir).is_err(), "{key}")
    }
    let mut bad = good.clone();
    bad["entries"][0]["robot"]["policy"] = json!(7);
    fs::write(&path, bad.to_string()).unwrap();
    assert!(Session::load::<Toy>(&dir).is_err())
}
