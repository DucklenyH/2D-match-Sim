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
    Program { start, key, blocks: vec![Block { from: None, steps: vec![plain(Cmd::Stay(Place::At(STARTS[start])))] }] }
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
/// One robot with one order, its partners parked along the source-side wall, or along the amp-side wall for a negative `x`.
fn solo(first: Vec<Cmd>, x: f64) -> Control {
    let y = if x < 0. { 7.6 } else { 0.6 };
    let x = x.abs();
    let far = move |x: f64| Place::At(v(x, y));
    let one = |c: Vec<Cmd>, start| Program { start, key: Key::Slot, blocks: vec![Block { from: None, steps: c.into_iter().map(|c| Step { limit: 60., ..plain(c) }).collect() }] };
    Control::Program(Box::new(Alliance { robots: [one(first, 0), one(vec![Cmd::Stay(far(x))], 1), one(vec![Cmd::Stay(far(x + 1.5))], 3)], shared: [V::ZERO; SHARED], amplify: None, high: None, feed: None }))
}
/// All ordered pairs of strong robots as mover and opponent, `seeds` times.
fn pairs<T: Send>(seeds: u32, f: impl Fn([&'static crate::Spec; 6], u32) -> T + Sync) -> Vec<T> {
    (0..seeds * 30).into_par_iter().map(|k| {
        let (a, mut b) = ((k % 6) as usize, (k / 6 % 5) as usize);
        if b >= a { b += 1 }
        let o = (0..6).filter(|&x| x != a && x != b).collect::<Vec<_>>();
        f([a, o[0], o[1], b, o[2], o[3]].map(|k| &ROSTER[k]), 654000 + k)
    }).collect()
}
fn scene<'a>(team: [&crate::Spec; 6], c: [&'a Control; 2], seed: u32, mover: V, other: V) -> World<'a> {
    let mut w = World::new(team, c, seed, false);
    w.set_clock(AUTO + GAP);
    w.quiet = true;
    for i in 0..6 { w.bots[i].b.p = [mover, v(7., 0.6), v(8.5, 0.6), other, v(13.5, 7.), v(12., 7.)][i] }
    w
}
fn avg(x: impl Iterator<Item = f64>) -> f64 { let x: Vec<f64> = x.collect(); x.iter().sum::<f64>() / x.len() as f64 }
fn round(x: f64) -> f64 { (x * 100.).round() / 100. }
/// Mean seconds for 25 ft without and with an opponent in the way, and the loss of average speed in percent. `loaded`: with a note over
/// open carpet to the own speaker. Otherwise empty through the gap between the stage and the long wall, on the way to the source.
pub fn crossing(foe_cmd: Cmd, loaded: bool, seeds: u32) -> [f64; 3] {
    let (to, toward, other) = if loaded { (FAR[1], v(10.5, 6.5), v(7.4, 6.1)) } else { (v(13.2, 1.5), v(5.5, 1.5), v(9.5, 1.5)) };
    let from = to + (toward - to).unit() * (25. * FOOT);
    let runs = pairs(seeds, |team, seed| {
        let mover = solo(vec![Cmd::Go(Place::At(to))], if loaded { 7. } else { -5.5 });
        [Cmd::Stay(Place::At(v(1., 7.6))), foe_cmd].map(|c| {
            let foe = solo(vec![c], if loaded { 3. } else { -3. });
            let mut w = scene(team, [&mover, &foe], seed, from, other);
            if !loaded {
                let n = w.bots[0].note.take().unwrap();
                w.notes[n] = Note::Scored;
                w.bots[1].b.p = v(7., 7.);
                w.bots[2].b.p = v(5.5, 7.)
            }
            if matches!(c, Cmd::Stay(_)) { w.bots[3].b.p = v(16., 7.5) }
            let start = w.tick;
            while w.bots[0].b.p.dist(to) > 0.3 && w.tick < start + 600 { w.step() }
            (w.tick - start) as f64 * DT
        })
    });
    let (a, b) = (avg(runs.iter().map(|r| r[0])), avg(runs.iter().map(|r| r[1])));
    [round(a), round(b), round(100. * (1. - a / b))]
}
/// Mean seconds to fetch a note lying in the gap between the stage and the long wall, from 4 m away, without and with an opponent.
pub fn contested_pickup(foe_cmd: Cmd, seeds: u32) -> [f64; 3] {
    let note = v(9.6, 1.4);
    let runs = pairs(seeds, |team, seed| {
        let mover = solo(vec![Cmd::Take { at: Place::At(note), r: 1. }], -5.5);
        [Cmd::Stay(Place::At(v(1., 7.6))), foe_cmd].map(|c| {
            let foe = solo(vec![c], -3.);
            let mut w = scene(team, [&mover, &foe], seed, note - v(4., 0.), v(11., 1.4));
            let n = w.bots[0].note.unwrap();
            w.notes[n] = Note::Floor(note);
            w.bots[0].note = None;
            w.bots[1].b.p = v(7., 7.);
            w.bots[2].b.p = v(5.5, 7.);
            if matches!(c, Cmd::Stay(_)) { w.bots[3].b.p = v(16., 7.5) }
            let start = w.tick;
            while w.bots[0].note.is_none() && w.tick < start + 600 { w.step() }
            (w.tick - start) as f64 * DT
        })
    });
    let (a, b) = (avg(runs.iter().map(|r| r[0])), avg(runs.iter().map(|r| r[1])));
    [round(a), round(b), round(100. * (1. - a / b))]
}
/// Of 10 loaded trips to the speaker with one opponent of legal height right in front: how many end with an unblocked shot
/// within 3 seconds of the time the same trip takes alone.
pub fn evasion(foe_cmd: Cmd, seeds: u32) -> f64 {
    let ok = pairs(seeds, |team, seed| {
        let wall = crate::Spec { tall: true, ..team[3].clone() };
        let team = [team[0], team[1], team[2], &wall, team[4], team[5]];
        let mover = solo(vec![Cmd::Speaker { min: 0.75 }], 7.);
        let time = [Cmd::Stay(Place::At(v(1., 7.6))), foe_cmd].map(|c| {
            let foe = solo(vec![c], 3.);
            let mut w = scene(team, [&mover, &foe], seed, v(7.5, 6.), v(6.4, 5.9));
            if matches!(c, Cmd::Stay(_)) { w.bots[3].b.p = v(16., 7.5) }
            let start = w.tick;
            while w.bots[0].note.is_some() && w.tick < start + 400 { w.step() }
            (w.tick - start) as f64 * DT
        });
        (time[1] < time[0] + 3.) as u8 as f64
    });
    round(10. * avg(ok.into_iter()))
}
/// Median seconds from 6 m before the source until the note is in, and seconds of it spent at creeping speed or below after the
/// robot had been faster.
pub fn supply(seeds: u32) -> [f64; 2] {
    let runs = pairs(seeds, |team, seed| {
        let (mover, foe) = (solo(vec![Cmd::Source], -5.5), solo(vec![Cmd::Stay(Place::At(v(1., 7.6)))], -3.));
        let mut w = scene(team, [&mover, &foe], seed, v(8.7, 1.5), v(16., 7.5));
        let n = w.bots[0].note.take().unwrap();
        w.notes[n] = Note::Scored;
        w.bots[1].b.p = v(7., 7.);
        w.bots[2].b.p = v(5.5, 7.);
        let start = w.tick;
        let (mut fast, mut slow) = (false, 0.);
        while w.tick < start + 600 && w.bots[0].note.is_none() {
            w.step();
            let u = w.bots[0].b.vel.len();
            fast |= u > CREEP + 0.3;
            if fast && u < CREEP + 0.1 { slow += DT }
        }
        ((w.tick - start) as f64 * DT, slow)
    });
    [round(median(runs.iter().map(|r| r.0).collect())), round(median(runs.iter().map(|r| r.1).collect()))]
}
/// Executed seconds for 10 m, and the median miss in feet of throws at a spot 25 ft away.
pub fn trips(seeds: u32) -> [f64; 2] {
    let runs = pairs(seeds, |team, seed| {
        let foe = solo(vec![Cmd::Stay(Place::At(v(1., 7.6)))], 3.);
        let mover = solo(vec![Cmd::Go(Place::At(v(13., 7.)))], 7.);
        let mut w = scene(team, [&mover, &foe], seed, v(3., 7.), v(16., 7.5));
        w.bots[4].b.p = v(14., 3.);
        w.bots[5].b.p = v(12., 3.);
        let start = w.tick;
        while (w.bots[0].b.p.dist(v(13., 7.)) > 0.2 || w.bots[0].b.vel.len() > 0.5) && w.tick < start + 600 { w.step() }
        let time = (w.tick - start) as f64 * DT;
        let to = v(12.2, 4.1);
        let mover = solo(vec![Cmd::Release { to: Place::At(to), legal: false }, Cmd::Stay(Place::By(Anchor::Me, V::ZERO))], 7.);
        let mut w = scene(team, [&mover, &foe], seed, to - v(25. * FOOT, 0.), v(16., 7.5));
        while w.stats.passes.first().is_none_or(|p| p.landed.is_none()) && w.tick < start + 600 { w.step() }
        (time, w.stats.passes.first().and_then(|p| p.landed).map_or(99., |l| l.dist(to)) / FOOT)
    });
    [round(avg(runs.iter().map(|r| r.0))), round(median(runs.iter().map(|r| r.1).collect()))]
}
/// What the present world answers to the human number sheet, for the median strong robot.
pub fn numbers() -> Value {
    let f = physics();
    let c = load("idle").unwrap();
    let w = World::new([0, 1, 2, 3, 4, 5].map(|k| &ROSTER[k]), [&c, &c], 1, false);
    let med = |g: &dyn Fn(&crate::Spec) -> f64| (median(w.bots.iter().map(|b| g(&b.rated)).collect()) * 1000.).round() / 1000.;
    let [drive, miss] = trips(20);
    let (smart, plain) = (Cmd::Defend(Foe::Slot(0)), Cmd::Contest(Foe::Slot(0)));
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
        "3 driven 10 m in play, s": drive, "4 source: s from 6 m away until the note is in, and of it at creeping speed": supply(20), "4 slowed driving, s": f.ground,
        "8 median miss of throws in play, ft": miss,
        "9 open carpet: free s, blocked s, % slower": crossing(smart, true, 20), "9 gap at the stage: free s, blocked s, % slower": crossing(smart, false, 20),
        "9 fetching a note in that gap: free s, blocked s, % slower": contested_pickup(smart, 20),
        "shots off within 3 s against a close defender, of 10 (not fitted)": evasion(smart, 20),
        "9 and 10 with the plain contest: open, gap, fetch, shots": [json!(crossing(plain, true, 20)), json!(crossing(plain, false, 20)), json!(contested_pickup(plain, 20)), json!(evasion(plain, 20))],
        "10 shots left with a robot in the way, of 10": f.shade.map(|x| x * 10.),
        "11 climb, s": med(&|s| s.climb.0),
        "12 trap, of 10": median(traps), "12 whole try, s": med(&|s| trap_left(s.climb.0)),
        "physics": f,
    })
}
