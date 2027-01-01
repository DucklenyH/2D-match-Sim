//! Reading programs from files, and the physical readout that maps the human number sheet to the simulator.
use crate::{ROSTER, control::*, field::*, search::*, world::{program::*, *}};
use rayon::prelude::*;
use serde_json::{Value, json};
use sim_core::{V, v};

fn plain(cmd: Cmd) -> Step { Step { cmd, only_if: None, until: None, limit: 60. } }
/// The plain loop used when a robot's job is removed: collect anything, score in the speaker, climb late. Never in the search.
pub fn simple_loop(start: usize, key: Key) -> Program {
    Program { start, key, blocks: vec![
        Block { from: None, steps: vec![plain(Cmd::Collect { share: false }), plain(Cmd::Speaker { min: 0.8 })] },
        Block { from: Some(Cond { not: false, test: Test::TimeLeft(14.) }), steps: vec![plain(Cmd::Climb(Chain::Nearest))] },
    ] }
}
pub fn idle(start: usize, key: Key) -> Program {
    Program { start, key, blocks: vec![Block { from: None, steps: vec![plain(Cmd::Stay(Place::By(Anchor::Me, V::ZERO)))] }] }
}
/// `prog:FILE[@k][!idle=role][!loop=role]`, where FILE holds one alliance or a list of archive entries; `loops` and `idle` are
/// three simple loops and three parked robots.
pub fn load(name: &str) -> Option<Control> {
    let mut parts = name.split('!');
    let base = parts.next().unwrap();
    let keys = [Key::Slot; 3];
    let team = |f: fn(usize, Key) -> Program| Alliance { robots: std::array::from_fn(|k| f([0, 1, 3][k], keys[k])), shared: [V::ZERO; SHARED], amplify: None, high: None, feed: None };
    let mut a = match base {
        "loops" => team(simple_loop),
        "idle" => team(idle),
        _ => {
            let f = base.strip_prefix("prog:")?;
            let (f, k) = f.split_once('@').map_or((f, 0), |(f, k)| (f, k.parse::<usize>().expect("place in the list")));
            let v: Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f}: {e}"))).unwrap();
            let v = if v.is_array() { v[k].clone() } else { v };
            serde_json::from_value(if v.get("plan").is_some() { v["plan"].clone() } else { v }).expect("an alliance")
        }
    };
    for p in parts {
        let (what, role) = p.split_once('=').expect("!idle=role or !loop=role");
        let role: usize = role.parse().unwrap();
        let old = &a.robots[role];
        a.robots[role] = match what { "idle" => idle(old.start, old.key), "loop" => simple_loop(old.start, old.key), _ => panic!("unknown change {what}") };
    }
    assert!(a.valid());
    Some(Control::Program(Box::new(a)))
}
/// Mean behaviour of both sides, by role.
pub fn behaviour(a: &Control, b: &Control, seed: u32, n: u32) -> Value {
    let all: Vec<(f64, Behaviour)> = (0..n).into_par_iter().map(|k| duel(Goal::Match, a, b, seed + k)).collect();
    let m: Vec<f64> = all.iter().map(|x| x.0).collect();
    let (mean, ci) = crate::play::interval(&m);
    let role = |r: usize| BEHAVIOUR.iter().enumerate().map(|(k, name)| {
        let x = all.iter().map(|a| a.1[r * MEASURES + k]).sum::<f64>() / n as f64;
        (name.to_string(), json!((x * 100.).round() / 100.))
    }).collect::<serde_json::Map<_, _>>();
    json!({"margin": mean, "ci95": ci, "roles": [role(0), role(1), role(2)]})
}
fn median(mut x: Vec<f64>) -> f64 {
    x.sort_by(f64::total_cmp);
    let n = x.len();
    (x[(n - 1) / 2] + x[n / 2]) / 2.
}
const FOOT: f64 = 0.3048;
/// Extra seconds to cover 25 ft with an opponent in the way, over the strong robots: with a note towards the own speaker, which
/// is where the contact model expects a loaded robot to go. On other trips a defender can be wrong about the way.
pub fn crossing(seeds: u32) -> (f64, f64, f64) {
    let to = FAR[1];
    let from = to + (v(10.5, 6.5) - to).unit() * (25. * FOOT);
    let far = |x: f64| Place::At(v(x, 0.6));
    let one = |c: Cmd, start| Program { start, key: Key::Slot, blocks: vec![Block { from: None, steps: vec![Step { limit: 60., ..plain(c) }] }] };
    let side = |c: Cmd, x: f64| Control::Program(Box::new(Alliance { robots: [one(c, 0), one(Cmd::Stay(far(x)), 1), one(Cmd::Stay(far(x + 1.5)), 3)], shared: [V::ZERO; SHARED], amplify: None, high: None, feed: None }));
    let runs: Vec<[f64; 2]> = (0..seeds * 30).into_par_iter().map(|k| {
        let (a, mut b) = ((k % 6) as usize, (k / 6 % 5) as usize);
        if b >= a { b += 1 }
        let other = (0..6).filter(|&x| x != a && x != b).collect::<Vec<_>>();
        let team = [a, other[0], other[1], b, other[2], other[3]].map(|k| &ROSTER[k]);
        let mover = side(Cmd::Go(Place::At(to)), 7.);
        [Cmd::Stay(far(4.)), Cmd::Contest(Foe::Slot(0))].map(|c| {
            let foe = side(c, 3.);
            let mut w = World::new(team, [&mover, &foe], 654000 + k / 30, false);
            w.set_clock(AUTO + GAP);
            w.quiet = true;
            // Every robot keeps its preload; only the two in question move about.
            for i in 0..6 { w.bots[i].b.p = [from, v(7., 0.6), v(8.5, 0.6), v(7.4, 6.1), v(13.5, 2.5), v(12., 2.5)][i] }
            let start = w.tick;
            while w.bots[0].b.p.dist(to) > 0.3 && w.tick < start + 1200 { w.step() }
            (w.tick - start) as f64 * DT
        })
    }).collect();
    let mean = |k: usize| runs.iter().map(|r| r[k]).sum::<f64>() / runs.len() as f64;
    let mut extra: Vec<f64> = runs.iter().map(|r| r[1] - r[0]).collect();
    extra.sort_by(f64::total_cmp);
    (mean(0), mean(1), extra[extra.len() / 2])
}
/// What the present world answers to the human number sheet, for the median strong robot.
pub fn numbers() -> Value {
    let f = physics();
    let c = load("idle").unwrap();
    let w = World::new([0, 1, 2, 3, 4, 5].map(|k| &ROSTER[k]), [&c, &c], 1, false);
    let med = |g: &dyn Fn(&crate::Spec) -> f64| (median(w.bots.iter().map(|b| g(&b.rated)).collect()) * 1000.).round() / 1000.;
    let (free, held, extra) = crossing(20);
    let traps: Vec<f64> = w.bots.iter().filter(|b| b.rated.trap > 0.).map(|b| b.rated.trap * 10.).collect();
    json!({
        "1 range for 8 of 10, ft": med(&|s| (s.range + 0.55 * (s.near / 0.8 - 1.).ln() - R) / FOOT),
        "2 stop to release, s": med(&|s| s.aim),
        "3 drive 10 m, s": med(&|s| ride(s.speed, s.accel, V::ZERO, v(0., 10.))),
        "4 source stop, s": med(&|s| s.source),
        "5 floor pickup, of 10": med(&|s| s.floor.1 * 10.),
        "6 amp stop, s": med(&|s| s.amp.0),
        "7 longest throw, ft": f.pass_max / FOOT,
        "8 median miss at 25 ft, ft": med(&|s| 1.1774 * s.scatter * 25.),
        "8 roll on top, m": f.roll,
        "9 extra seconds, median": extra, "9 free and contested mean, s": [free, held],
        "10 shots left behind a tall robot, of 10": f.shade[0] * 10.,
        "11 climb, s": med(&|s| s.climb.0),
        "12 trap, of 10": median(traps),
        "physics": f,
    })
}
