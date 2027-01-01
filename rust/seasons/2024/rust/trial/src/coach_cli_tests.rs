//! Continuing from a trained joint coach, and training its passing weights only.
use super::*;
use crate::joint::*;
use sim_core::{Random, discovery::EsResult};
use std::{collections::HashSet, path::PathBuf};

const S41: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../policies/warm/joint/s41.coach.json");
const S42: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../policies/warm/joint/s42.coach.json");
const ROW: usize = 3 * JOINT_WIDTH + 5;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trial-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}
/// Four generations of four calls and the final selection of thirty. A match of two joint coaches takes a while.
fn tiny() -> EsConfig {
    EsConfig { duels: 2, duel_seeds: 2, pools: 1, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(46, 0.) }
}
fn bits(p: &Policy) -> Vec<u64> {
    p.weights().iter().map(|w| w.to_bits()).collect()
}
/// A run, then a copy cut in the middle of a record, which must end the same.
fn run_and_resume(dir: &Path, seed: u32, source: &str, passing: bool) -> (Saved, String) {
    let begin = || origin(source, false);
    let whole = train(true, &dir.join("whole"), seed, begin(), passing.then_some(ONLY_PASSING), None, tiny());
    let cut = dir.join("cut");
    fs::create_dir_all(&cut).unwrap();
    let (note, log) = (format!("s{seed}.journal.json"), format!("s{seed}.journal"));
    fs::copy(dir.join("whole").join(&note), cut.join(&note)).unwrap();
    fs::write(cut.join(&log), &fs::read(dir.join("whole").join(&log)).unwrap()[..16 * 30 + 5]).unwrap();
    let again = train(true, &cut, seed, begin(), passing.then_some(ONLY_PASSING), None, tiny());
    assert!((30..46).contains(&again.resumed_calls), "{}", again.resumed_calls);
    assert_eq!((whole.callback_calls, again.callback_calls, whole.resumed_calls), (46, 46, 0));
    assert!(whole.champions.iter().map(bits).eq(again.champions.iter().map(bits)), "resumed run differs");
    assert_eq!(whole.fixture_seeds, again.fixture_seeds);
    let file = dir.join("whole").join(format!("s{seed}.coach.json")).to_str().unwrap().to_string();
    let saved = load(&file);
    assert!(saved.champions.iter().map(bits).eq(whole.champions.iter().map(bits)), "the file differs");
    (saved, file)
}
/// The source is recorded, and the run began at exactly its last champion.
fn comes_from(s: &Saved, file: &str) {
    let source = load(file);
    let o = s.from.as_ref().unwrap();
    assert_eq!((o.file.as_str(), o.champion, &o.crowd), (file, source.champions.len() - 1, &None));
    assert_eq!(o.sha256, sha256(&fs::read(file).unwrap()));
    let union: BTreeSet<u32> = source.fixture_seeds.iter().chain(source.from.iter().flat_map(|o| &o.fixture_seeds)).copied().collect();
    assert_eq!(o.fixture_seeds, union);
    assert_eq!(s.seen(), &union | &s.fixture_seeds);
    assert_eq!(bits(&s.champions[0]), bits(source.champions.last().unwrap()), "the start differs from the source");
    assert_eq!((s.version, s.habits, s.relay_start), (VERSIONS[1], Habits::default(), None));
}

#[test]
fn a_joint_coach_can_be_continued() {
    let dir = folder("free");
    let (s, _) = run_and_resume(&dir, 610_061, S41, false);
    comes_from(&s, S41);
    // From `sha256sum`, not from this program.
    assert_eq!(s.from.as_ref().unwrap().sha256, "6bd687e7464873d32cda3fe8362d4c31ca9c1a0245f38f66f02456aed73b1a14");
    assert_eq!(s.trained, None);
    // Everything takes part.
    let (a, b) = (s.champions[0].weights(), s.champions[4].weights());
    assert!(a.iter().zip(b).filter(|(a, b)| a != b).count() > a.len() * 99 / 100);
    fs::remove_dir_all(dir).unwrap()
}
#[test]
fn a_passing_stage_moves_passing_only_and_can_be_continued() {
    let dir = folder("stages");
    let free = passing_weights();
    let (one, file) = run_and_resume(&dir.join("one"), 610_062, S42, true);
    comes_from(&one, S42);
    assert_eq!(one.trained.as_deref(), Some(ONLY_PASSING));
    assert_eq!(one.es.weights, [free.iter().filter(|f| **f).count(); 2], "the report counts what was trained");
    let source = load(S42).champions.pop().unwrap();
    assert_eq!(one.champions.len(), 6);
    for (n, p) in one.champions.iter().enumerate() {
        for (k, f) in free.iter().enumerate() {
            assert!(*f || p.weights()[k].to_bits() == source.weights()[k].to_bits(), "champion {n}: fixed weight {k} moved")
        }
        let moved = free.iter().enumerate().filter(|(k, f)| **f && p.weights()[*k] != source.weights()[*k]).count();
        assert!(if n == 0 { moved == 0 } else { moved > 0 }, "champion {n}: {moved} moved")
    }
    // Another setup must not pick up this journal.
    let other = dir.join("other");
    fs::create_dir_all(&other).unwrap();
    for end in ["journal", "journal.json"] { fs::copy(dir.join(format!("one/whole/s610062.{end}")), other.join(format!("s610062.{end}"))).unwrap(); }
    assert!(std::panic::catch_unwind(|| train(true, &other, 610_062, origin(S42, false), None, None, tiny())).is_err());

    // Stage two: everything free again, from the last champion of stage one.
    train(true, &dir.join("two"), 611_062, origin(&file, false), None, None, tiny());
    let last = dir.join("two/s611062.coach.json").to_str().unwrap().to_string();
    let two = load(&last);
    comes_from(&two, &file);
    assert_eq!(two.trained, None);
    let root = load(S42).seen();
    assert_eq!(two.seen(), &(&root | &one.fixture_seeds) | &two.fixture_seeds);
    assert!(one.fixture_seeds.len() > 5 && two.fixture_seeds.is_disjoint(&one.fixture_seeds) && one.fixture_seeds.is_disjoint(&root));
    let moved = free.iter().enumerate().filter(|(k, f)| !**f && two.champions[5].weights()[*k] != source.weights()[*k]).count();
    assert!(moved > 5000, "{moved}");
    // No stage's fixture can be evaluated, the first source's included. Refused before any match.
    for s in [&root, &one.fixture_seeds, &two.fixture_seeds].map(|s| *s.first().unwrap()) {
        let args = [dir.join("no.json").to_str().unwrap().into(), s.to_string(), "1".into(), format!("{}:cycle", relative(&last))];
        assert!(std::panic::catch_unwind(|| eval(&args, &|_| panic!("played"))).unwrap_err().downcast_ref::<String>().unwrap().contains("used in training"))
    }
    fs::remove_dir_all(dir).unwrap()
}
/// Side names must not contain the colon of a drive.
fn relative(path: &str) -> String {
    path.split_once(':').map_or(path, |p| p.1).into()
}
#[test]
fn the_passing_list_is_what_it_says() {
    let free = passing_weights();
    assert_eq!(free.len(), ROWS * ROW);
    // By name: all of four rows; two inputs of PICK and three of each other pair row, in all three parts of a row.
    let input = |row: usize, k: usize| [1 + k, JOINT_WIDTH + 3 + k, 2 * JOINT_WIDTH + 5 + k].map(|j| row * ROW + j);
    let mut expect = HashSet::new();
    for row in [PASS, MEET, KINDS + PASS, KINDS + MEET] { expect.extend(row * ROW..(row + 1) * ROW) }
    for k in [FLYING, FLYING + 1] { expect.extend(input(PICK, k)) }
    for row in KINDS..ROWS { for k in [PASS, FED, KINDS + 8] { expect.extend(input(row, k)) } }
    assert_eq!(free.iter().enumerate().filter(|(_, f)| **f).map(|(k, _)| k).collect::<HashSet<_>>(), expect);
    assert_eq!(expect.len(), 4 * ROW + 6 + 15 * 9);
}
/// `p` with new random values in all free weights.
fn scrambled(p: &Policy, seed: u32) -> Policy {
    let mut r = Random(seed);
    let mut json = json!(p);
    for (k, f) in passing_weights().iter().enumerate() {
        if *f { json["weights"][k] = ((r.draw() - 0.5) * 4.).into() }
    }
    serde_json::from_value(json).unwrap()
}
/// Whatever the free weights are, they say nothing about a team plan without a pass, a wait for one or a pass in the air.
#[test]
fn without_a_pass_the_choice_is_the_sources() {
    let (mut plain, mut kept, mut changed, mut idle) = (0, 0, 0, 0);
    for (file, seed) in [(S41, 610_030), (S42, 610_031)] {
        let source = load(file).champions.pop().unwrap();
        let other = scrambled(&source, seed);
        let mut w = game_start(&source, seed);
        while w.1.tick < TICKS {
            let world = &mut w.1;
            world.step();
            if world.tick % 10 != 0 || world.tick > AUTO && world.tick < AUTO + GAP { continue }
            for side in 0..2 {
                let team = world.actors(side);
                let pass = |c: &Cand| matches!(c.act, PASS | MEET) || c.act == PICK && matches!(world.notes[c.target], Note::Pass { .. });
                let find = |team: &[Actor], p: &Policy| joint::search(world, side, team, p, &mut Random(world.tick as u32), LIMIT);
                // Without the options about passing both agree on the plan and, to the last bit, on its worth.
                let bare: Vec<Actor> = team.iter().map(|a| Actor { who: a.who, now: a.now && !pass(&a.options[0]), options: a.options.iter().filter(|c| !pass(c)).copied().collect() }).collect();
                // Somebody is throwing right now.
                if bare.iter().any(|a| a.options.is_empty()) { continue }
                let (a, b) = (find(&bare, &source), find(&bare, &other));
                assert_eq!((&a.0, a.1.to_bits()), (&b.0, b.1.to_bits()), "tick {} side {side}", world.tick);
                plain += 1;
                // With them, a plan may only differ because one of the two contains such a job.
                let (a, b) = (find(&team, &source).0, find(&team, &other).0);
                let about = |n: &[usize]| team.iter().zip(n).any(|(t, n)| pass(&t.options[*n]));
                if a == b { kept += 1 } else {
                    assert!(about(&a) || about(&b), "tick {} side {side}", world.tick);
                    changed += 1;
                    // The mask's known gap: waiting at a landing is free even if nobody passes.
                    let job = |n: &[usize], act| team.iter().zip(n).any(|(t, n)| t.options[*n].act == act);
                    idle += (job(&b, MEET) && !job(&b, PASS) && !world.notes.iter().any(|n| matches!(n, Note::Pass { .. }))) as u32
                }
            }
        }
    }
    println!("{plain} positions without passing options agree; of the same with them {kept} agree and {changed} differ, {idle} of those by waiting with no pass about");
    assert!(plain > 1000 && kept > 0 && changed > 100 && idle > 0);
}
/// A match of a policy against itself, before its first step. The control is leaked: a few kilobytes of a test.
fn game_start(p: &Policy, seed: u32) -> (u32, World<'static>) {
    let c: &'static Control = Box::leak(Box::new(control(true, p)));
    (seed, World::new(crate::draft(seed).map(|k| &crate::ROSTER[k]), [c, c], seed, false))
}
/// The search never sees the fixed weights' own walk: with other values there, even at the limit of 8, the free weights
/// take the same path to the same choice.
#[test]
fn the_walk_of_fixed_weights_stays_outside() {
    let free = passing_weights();
    let a = load(S41).champions.pop().unwrap();
    let mut json = json!(a);
    for (k, f) in free.iter().enumerate() { if !*f { json["weights"][k] = if k % 2 == 0 { 8. } else { -7.9 }.into() } }
    let b: Policy = serde_json::from_value(json).unwrap();
    let run = |base: &Policy| -> (Vec<Vec<u64>>, EsResult) {
        let real = |p: &Policy| hold_fixed(p, base, &free);
        let r = evolution_strategy(base.clone(), 610_063, &EsConfig { duels: 16, duel_seeds: 4, pools: 8, pool_seeds: 2, ..EsConfig::for_budget(1000, 0.) }, |p, q, s| {
            let (p, q) = (real(p), real(q));
            // Rough, often zero and free of the fixed weights, like the margins of this stage.
            let worth = |p: &Policy| p.weights().iter().zip(&free).enumerate().filter(|(_, (_, f))| **f)
                .map(|(k, (w, _))| w * ((k as u32).wrapping_mul(s | 1) % 7) as f64).sum::<f64>();
            ((worth(&p) - worth(&q)) / 20.).trunc()
        });
        (r.champions.iter().map(|p| real(p).weights().iter().zip(&free).filter(|(_, f)| **f).map(|(w, _)| w.to_bits()).collect()).collect(), r)
    };
    let ((x, r), (y, s)) = (run(&a), run(&b));
    assert!(x == y && x[0] != *x.last().unwrap());
    assert_eq!((r.report.chosen, &r.report.finalists, r.report.lead), (s.report.chosen, &s.report.finalists, s.report.lead));
    // The unmasked centre does wander, which only its own diagnostics show.
    let k = free.iter().position(|f| !f).unwrap();
    assert_ne!(r.champions[0].weights()[k], r.champions[12].weights()[k]);
    assert_ne!(r.report.generations.last().unwrap().size, s.report.generations.last().unwrap().size)
}
/// Every command prints the physics, and files keep them.
#[test]
fn physics_have_names() {
    let amps = Physics { all_amp: true, ..Physics::NORMAL };
    assert_eq!(physics_name(&Physics::NORMAL), "normal");
    assert_eq!(physics_name(&amps), "all_amp=true");
    assert_eq!(physics_name(&Physics { speed: 0.9, ..amps }), "all_amp=true speed=0.9");
    for p in [Physics::NORMAL, amps] { assert_eq!(serde_json::from_value::<Physics>(json!(p)).unwrap(), p) }
    // Files from before the option say nothing about it.
    assert!(json!(Physics::NORMAL).get("all_amp").is_none());
}
#[test]
fn starts_that_make_no_sense_are_refused() {
    let none = |f: fn()| assert!(std::panic::catch_unwind(f).is_err());
    none(|| { origin(S41, true); });
    none(|| { start(false, &origin(S41, false)); });
    none(|| { train(false, &folder("bad"), 610_064, Start::Fresh(Habits::default(), None), Some(ONLY_PASSING), None, tiny()); });
    let _ = fs::remove_dir_all(folder("bad"));
}

/// A report plays the same matches as an evaluation, and says what was played.
#[test]
fn a_report_has_the_margins_of_an_evaluation() {
    let dir = folder("report");
    let out = |name: &str| dir.join(name).to_str().unwrap().to_string();
    let match_ups = [format!("{}:cycle", relative(S41)), "relay:guard".to_string()];
    let args = |name: &str| [vec![out(name), "610040".into(), "2".into()], match_ups.to_vec()].concat();
    let sides = |name: &str| side(name).unwrap_or_else(|| Control::Manual(match name { "cycle" => Style::Cycle, "relay" => Style::Relay, "guard" => Style::Guard, _ => panic!() }));
    eval(&args("eval.json"), &sides);
    report(&args("report.json"), &sides);
    let read = |name: &str| -> Value { serde_json::from_slice(&fs::read(out(name)).unwrap()).unwrap() };
    let (e, r) = (read("eval.json"), read("report.json"));
    for k in 0..2 {
        let (x, y) = (&e["rows"][k], &r["rows"][k]);
        for part in ["a", "b", "mean", "ci95", "won", "lost", "margins", "disjoint"] { assert_eq!(x[part], y[part], "{part}") }
        for (n, s) in ["side_a", "side_b"].iter().enumerate() {
            assert!((x["mean_score"][n].as_f64().unwrap() - y[s]["score"].as_f64().unwrap()).abs() < 1e-9)
        }
    }
    assert_eq!(r["physics"], json!(physics()));
    assert_eq!(r["rows"][0]["files"][0]["sha256"], sha256(&fs::read(S41).unwrap()));
    assert!(r["rows"][0]["files"][1].is_null() && r["program_sha256"].as_str().unwrap().len() == 64);
    // The relay style throws to one spot only.
    let passes = &r["rows"][1]["side_a"]["passes"];
    for (k, name) in crate::field::LANDING_NAMES.iter().enumerate() {
        assert_eq!(passes["by_spot"][name]["thrown"].as_f64().unwrap() > 0., k == 2, "{name}")
    }
    // Nobody plays a fixture of its own training here either.
    let seen = load(S41).seen().first().unwrap().to_string();
    assert!(std::panic::catch_unwind(|| report(&[out("no.json"), seen, "1".into(), match_ups[0].clone()], &|_| panic!("played"))).is_err());
    fs::remove_dir_all(dir).unwrap()
}

/// A coach that loves passing stops when passes are blocked, and keeps every other value.
#[test]
fn blocked_passes_leave_other_jobs_alone() {
    let fond = joint::relay_founder(Habits { hold: 1., space: 1. }, RelayStart { version: joint::RELAY_START, relay: 3., catch: 1. });
    let cut = joint::without_passes(&fond);
    let width = 3 * joint::JOINT_WIDTH + 5;
    for (k, (a, b)) in fond.weights().iter().zip(cut.weights()).enumerate() { assert!(k / width == PASS || a == b) }
    let thrown = |p: &Policy| (1..4).map(|s| {
        let c = Control::Joint(p.clone());
        game(&c, &c, s, false).stats.passes.len()
    }).sum::<usize>();
    assert!(thrown(&fond) > 10);
    assert_eq!(thrown(&cut), 0);
}

/// Exactly five weights move, all of them about passing, and never beyond 8.
#[test]
fn a_nudge_moves_five_weights() {
    let source = load(S41).champions.pop().unwrap();
    let n = Nudge { version: NUDGE, relay: 3., catch: 0.5, pass: 2., far: 1. };
    let places = [(KINDS + PASS, Some(FEEDS), 1.5), (KINDS + MEET, Some(FED), 1.5), (PICK, Some(FLYING), 0.5), (PASS, None, 2.), (PASS, Some(20), 1.)]
        .map(|(row, input, by)| (row * ROW + input.map_or(0, |k| k + 1), by));
    let out = nudged(&source, &n);
    for (k, (a, b)) in source.weights().iter().zip(out.weights()).enumerate() {
        match places.iter().find(|p| p.0 == k) {
            Some((_, by)) => { assert!(passing_weights()[k]); assert_eq!(*b, (a + by).clamp(-8., 8.)) }
            None => assert_eq!(a.to_bits(), b.to_bits(), "weight {k}"),
        }
    }
    assert_eq!(bits(&nudged(&source, &Nudge { version: NUDGE, ..Nudge::default() })), bits(&source));
    let most = Nudge { version: NUDGE, relay: 8., catch: 8., pass: 8., far: 8. };
    let twice = nudged(&nudged(&source, &most), &most);
    assert!(places.iter().all(|(k, _)| (0. ..=8.).contains(&twice.weights()[*k])) && twice.weights()[PASS * ROW] == 8.);
    for bad in [Nudge { version: 2, ..n }, Nudge { pass: -1., ..n }, Nudge { far: 9., ..n }] { assert!(std::panic::catch_unwind(|| nudged(&source, &bad)).is_err()) }
    // The far weight judges where the robot stands, alike for both colours.
    let c = Control::Joint(source.clone());
    for side in 0..2 {
        let mut w = World::new(crate::draft(610_080).map(|k| &crate::ROSTER[k]), [&c, &c], 610_080, false);
        w.set_clock(AUTO + GAP + 200);
        for x in [2., 8.27, 14.] {
            w.bots[side * 3].b.p = crate::field::own(side, sim_core::v(x, 2.));
            let o = w.options(side * 3).into_iter().find(|o| o.act == PASS).unwrap();
            assert!((single(&w, &o)[20] - (x / 8.27 - 1.)).abs() < 1e-9)
        }
    }
}
#[test]
fn a_nudged_start_is_recorded() {
    let dir = folder("nudge");
    let n = Nudge { version: NUDGE, relay: 0., catch: 0., pass: 5., far: 2. };
    let seed = 610_065;
    let begin = |n| origin_with(S41, false, false, n, None);
    let s = train(true, &dir, seed, begin(Some(n)), Some(ONLY_PASSING), None, tiny());
    let source = load(S41).champions.pop().unwrap();
    assert_eq!(bits(&s.champions[0]), bits(&nudged(&source, &n)));
    let s = load(dir.join(format!("s{seed}.coach.json")).to_str().unwrap());
    assert_eq!(s.from.as_ref().unwrap().nudge, Some(n));
    // Fixed weights are the source's in every champion, nudge or not.
    for p in &s.champions { for (k, f) in passing_weights().iter().enumerate() { assert!(*f || p.weights()[k].to_bits() == source.weights()[k].to_bits()) } }
    let header = fs::read_to_string(dir.join(format!("s{seed}.journal.json"))).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&header).unwrap()["from"]["nudge"], json!(n));
    // The journal continues with the same nudge only, and in the same physics only.
    fs::remove_file(dir.join(format!("s{seed}.coach.json"))).unwrap();
    let refused = |n| std::panic::catch_unwind(|| train(true, &dir, seed, begin(n), Some(ONLY_PASSING), None, tiny())).is_err();
    assert!(refused(None) && refused(Some(Nudge { pass: 4., ..n })));
    let mut other: Value = serde_json::from_str(&header).unwrap();
    other["physics"] = json!(Physics { all_amp: true, ..Physics::NORMAL });
    fs::write(dir.join(format!("s{seed}.journal.json")), serde_json::to_string_pretty(&other).unwrap()).unwrap();
    assert!(refused(Some(n)));
    fs::remove_dir_all(dir).unwrap()
}
/// Nothing about the new options is written when they are not used, so older journals still continue.
#[test]
fn a_plain_start_is_written_as_before() {
    let Start::From(_, _, o) = origin(S41, false) else { unreachable!() };
    let v = json!(o);
    let mut keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["champion", "file", "fixture_seeds", "sha256"])
}
#[test]
fn other_physics_need_permission() {
    let amps = Physics { all_amp: true, ..Physics::NORMAL };
    let ask = |old, now, allowed| std::panic::catch_unwind(|| changed_physics("x", old, now, allowed)).ok();
    assert_eq!(ask(Some(amps), amps, false), Some(None));
    assert_eq!(ask(None, Physics::NORMAL, false), Some(None));
    // The option was forgotten, in either direction.
    assert_eq!(ask(Some(amps), Physics::NORMAL, false), None);
    assert_eq!(ask(None, amps, false), None);
    // Allowed on purpose, and the former physics are kept.
    assert_eq!(ask(None, amps, true), Some(Some(Physics::NORMAL)));
    assert_eq!(ask(Some(amps), Physics::NORMAL, true), Some(Some(amps)));
    // Permission without a change: the option did not arrive.
    assert_eq!(ask(None, Physics::NORMAL, true), None);
    assert_eq!(ask(Some(amps), amps, true), None);
    for name in ["TRIAL_ALL_AMPS", "TRIAL_ALLAMP", "trial_x", "TRIAL_", "TRIAL_PRESSURES"] { assert_eq!(unknown_option(name), Some(name)) }
    for name in ["TRIAL_ALL_AMP", "TRIAL_FEED", "TRIAL_PRESSURE", "TRIAL_PRESSURE_HOLD", "PATH", "MY_TRIAL_X"] { assert_eq!(unknown_option(name), None) }
    assert_eq!(unknown_option("trial_all_amp").is_none(), cfg!(windows));
}
/// The whole command in a process of its own: options that cannot be meant stop it before any match.
#[test]
fn misspelt_options_stop_a_run() {
    if std::env::var("LEARN_FOR_TEST").is_ok() {
        let dir = std::env::var("LEARN_FOR_TEST").unwrap();
        // Too few calls for a run, so that one that gets past the checks stops as well, but says something else.
        let mut args: Vec<String> = ["joint", &dir, "610066", "50", &format!("+from={S41}")].map(String::from).into();
        args.extend(std::env::var("LEARN_MORE").unwrap().split_whitespace().map(String::from));
        learn(&args, &|_| panic!("no side"));
        return
    }
    let dir = folder("options");
    let run = |option: &str, more: &str| {
        let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "coach_cli::tests::misspelt_options_stop_a_run", "--nocapture"])
            .env("LEARN_FOR_TEST", &dir).env("LEARN_MORE", more).env(option, "1").output().unwrap();
        assert!(!out.status.success());
        String::from_utf8_lossy(&out.stderr).to_string()
    };
    std::thread::scope(|t| {
        t.spawn(|| assert!(run("TRIAL_ALL_AMPS", "+physics=changed").contains("TRIAL_ALL_AMPS is not a physics option")));
        t.spawn(|| assert!(run("TRIAL_ALL_AMP", "").contains("give +physics=changed")));
        t.spawn(|| assert!(run("TRAIL_ALL_AMP", "+physics=changed").contains("Is a TRIAL_ option missing?")));
        t.spawn(|| assert!(run("TRIAL_ALL_AMP", "+physics=changed +pass=5").contains("need at least 4 snapshots")));
    });
    fs::remove_dir_all(dir).unwrap()
}
#[test]
fn trial_changes_are_the_searchs_own() {
    let centre = nudged(&load(S42).champions.pop().unwrap(), &Nudge { version: NUDGE, pass: 5., ..Nudge::default() });
    let tried = trial_changes(&centre, 610_067, 8);
    let free = passing_weights();
    for pair in &tried { for p in pair { for (k, f) in free.iter().enumerate() { assert!(*f || p.weights()[k] == centre.weights()[k]) } } }
    // Opposite changes of the size that training uses.
    let scale = |k: usize| if [0, JOINT_WIDTH + 1, 2 * JOINT_WIDTH + 3].contains(&(k % ROW)) { 0.55 } else { 1. / (JOINT_WIDTH as f64).sqrt() };
    let (mut sum, mut n) = (0., 0.);
    for [p, q] in &tried { for k in (0..free.len()).filter(|k| free[*k]) {
        let (a, b, c) = (p.weights()[k], q.weights()[k], centre.weights()[k]);
        if a.abs() < 8. && b.abs() < 8. { assert!((a + b - 2. * c).abs() < 1e-9); sum += ((a - c) / scale(k)).powi(2); n += 1. }
    } }
    assert!(((sum / n as f64).sqrt() - EsConfig::for_budget(60_000, 0.).sigma).abs() < 0.01);
    assert_ne!(tried[0], tried[1])
}
/// The climb stage starts from the hand-written rows, moves only those two, and can be continued.
#[test]
fn a_climb_stage_moves_the_climb_rows_only() {
    let dir = folder("climb");
    let hand = [7., 2.5, 1., 8.];
    let begin = || origin_with(S41, false, false, None, Some(hand));
    let s = train(true, &dir.join("whole"), 610_071, begin(), Some(ONLY_CLIMB), None, tiny());
    let source = load(S41).champions.pop().unwrap();
    let start = climb::hand_set(&source, hand[0], hand[1], hand[2], hand[3]);
    // The search fills hinges that are all zero with small values. Their output weight stays zero, so they do nothing yet.
    let hinge = JOINT_WIDTH + 2;
    for (k, (a, b)) in s.champions[0].weights().iter().zip(start.weights()).enumerate() {
        let j = k % ROW;
        let output = (j > JOINT_WIDTH).then(|| k - (j - 1 - JOINT_WIDTH) % hinge);
        assert!(a.to_bits() == b.to_bits() || output.is_some_and(|o| o != k && start.weights()[o] == 0. && s.champions[0].weights()[o] == 0.), "{k}: {a} {b}")
    }
    assert_eq!((s.trained.as_deref(), s.from.as_ref().unwrap().hand, s.es.weights), (Some(ONLY_CLIMB), Some(hand), [2 * ROW; 2]));
    let row = |k: usize| k / ROW == CLIMB || k / ROW == KINDS + CLIMB;
    for p in &s.champions {
        for (k, (a, b)) in p.weights().iter().zip(source.weights()).enumerate() { assert!(row(k) || a.to_bits() == b.to_bits(), "{k}") }
    }
    assert!((0..start.weights().len()).filter(|&k| row(k)).filter(|&k| s.champions[4].weights()[k] != start.weights()[k]).count() > ROW);
    let cut = dir.join("cut");
    fs::create_dir_all(&cut).unwrap();
    fs::copy(dir.join("whole/s610071.journal.json"), cut.join("s610071.journal.json")).unwrap();
    fs::write(cut.join("s610071.journal"), &fs::read(dir.join("whole/s610071.journal")).unwrap()[..16 * 30 + 5]).unwrap();
    let again = train(true, &cut, 610_071, begin(), Some(ONLY_CLIMB), None, tiny());
    assert!(again.resumed_calls >= 30 && s.champions.iter().map(bits).eq(again.champions.iter().map(bits)));
    // Another stage or start cannot continue this journal.
    let refused = |b: Start, o| std::panic::catch_unwind(|| train(true, &cut.join("../other"), 610_071, b.clone(), o, None, tiny())).is_err();
    fs::create_dir_all(dir.join("other")).unwrap();
    fs::copy(cut.join("s610071.journal.json"), dir.join("other/s610071.journal.json")).unwrap();
    assert!(refused(begin(), Some(ONLY_PASSING)) && refused(begin(), None) && refused(origin(S41, false), Some(ONLY_CLIMB)));
    fs::remove_dir_all(dir).unwrap()
}
/// A coach trained inside a rule is saved with it, always plays with it, and both sides of training had it.
#[test]
fn a_rule_is_part_of_the_coach() {
    let (dir, spec) = (folder("rule"), "p0/3/20,m");
    let s = train(true, &dir, 610_081, origin(S41, false), None, Some(spec), tiny());
    let path = dir.join("s610081.coach.json").to_str().unwrap().to_string();
    assert_eq!((s.rule.as_deref(), load(&path).rule.as_deref()), (Some(spec), Some(spec)));
    let Some(saved) = side(&path) else { panic!() };
    let (by_hand, bare) = (Control::Ruled(s.champions.last().unwrap().clone(), Rules::parse(spec)), control(true, s.champions.last().unwrap()));
    let other = side(S41).unwrap();
    assert_eq!(pair(&saved, &other, 610_082), pair(&by_hand, &other, 610_082));
    let passes = |c: &Control| report::measures(&report::play_panel(c, &other, 610_083, 2), 0).pointer("/passes/thrown").unwrap().as_f64().unwrap();
    assert!(passes(&saved) > 10. && passes(&bare) < 5.);
    // Neither another rule nor none can continue the journal.
    for r in [None, Some("m")] {
        let note = dir.join("other"); fs::create_dir_all(&note).unwrap();
        fs::copy(dir.join("s610081.journal.json"), note.join("s610081.journal.json")).unwrap();
        assert!(std::panic::catch_unwind(|| train(true, &note, 610_081, origin(S41, false), None, r, tiny())).is_err());
    }
    fs::remove_dir_all(dir).unwrap()
}
/// Plan training moves only the weights of the choice, says what it met, and a stopped run ends the same.
#[test]
fn a_plan_stage_keeps_the_coach_and_can_be_continued() {
    let dir = folder("plan");
    let go = |d: &str, more: &[&str]| {
        let out = dir.join(d).to_str().unwrap().to_string();
        let args: Vec<String> = [out.as_str(), "5", "16", "611020", S41, "+against=T"].into_iter().chain(more.iter().copied()).map(String::from).collect();
        learn_plan(&args, 4)
    };
    let whole = go("whole", &[]);
    let path = dir.join("whole/s5.coach.json").to_str().unwrap().to_string();
    let saved = load(&path);
    assert!(saved.champions.iter().map(bits).eq([bits(load(S41).champions.last().unwrap())]));
    let about = saved.plan.as_ref().unwrap();
    let w: Vec<f64> = serde_json::from_value(about["weights"].clone()).unwrap();
    assert!(w != plan::HAND && Rules::parse(saved.rule.as_ref().unwrap()).score.unwrap() == w[..], "the rule holds the exact weights");
    assert_eq!((about["opponents"].clone(), saved.callback_calls, saved.fixture_seeds.len()), (json!(["T"]), 16, 8));
    let foe = side(S42).unwrap();
    assert_eq!(pair(&side(&path).unwrap(), &foe, 611_200), pair(&ruled(true, &saved.champions[0], Some(&Rules::parse(saved.rule.as_ref().unwrap()))), &foe, 611_200));
    for d in ["cut", "other"] {
        fs::create_dir_all(dir.join(d)).unwrap();
        fs::copy(dir.join("whole/s5.journal.json"), dir.join(d).join("s5.journal.json")).unwrap();
    }
    fs::write(dir.join("cut/s5.journal"), &fs::read(dir.join("whole/s5.journal")).unwrap()[..16 * 10 + 5]).unwrap();
    let again = go("cut", &[]);
    assert!(again.resumed_calls == 10 && again.rule == whole.rule);
    assert!(std::panic::catch_unwind(|| go("other", &["+start=zero"])).is_err() && std::panic::catch_unwind(|| go("other", &["+rule=P0/3/15,m"])).is_err());
    fs::remove_dir_all(dir).unwrap()
}
/// The field is trained against, recorded, kept by a resumed run and refused when it differs. Its control spends the same.
#[test]
fn practice_opponents_are_part_of_the_run() {
    let dir = folder("field");
    let config = |specs: &[&str]| {
        let c = EsConfig { pools: 2, pool_seeds: 2, duels: 2, duel_seeds: 1, snapshots: 4, selection_share: 0.72, ..EsConfig::for_budget(84, 0.) };
        if specs.is_empty() { c } else { c.with_field(specs.iter().map(|s| s.to_string()).collect(), 1) }
    };
    let camper = ["T".to_string(), format!("side={S42}")];
    let specs = camper.each_ref().map(String::as_str);
    let go = |name: &str, specs: &[&str]| train(true, &dir.join(name), 610_091, origin(S41, false), None, None, config(specs));
    let (whole, control) = std::thread::scope(|t| {
        let a = t.spawn(|| go("whole", &specs));
        let b = t.spawn(|| go("control", &[]));
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!((whole.callback_calls, whole.es.training_calls), (84, control.es.training_calls));
    // The control selects on fewer fixtures of one kind, and meets all fixtures of the training.
    assert_eq!(whole.fixture_seeds.intersection(&control.fixture_seeds).count(), 4 * 3 + 4);
    assert_ne!(bits(&whole.champions[4]), bits(&control.champions[4]));
    let header = |name: &str| -> Value { serde_json::from_slice(&fs::read(dir.join(name).join("s610091.journal.json")).unwrap()).unwrap() };
    let saved = load(dir.join("whole/s610091.coach.json").to_str().unwrap());
    let hash = json!({S42: sha256(&fs::read(S42).unwrap())});
    assert_eq!((&header("whole")["config"]["field"], &header("whole")["field_files"], saved.field_files), (&json!(specs), &hash, Some(hash.clone())));
    assert_eq!((saved.es.config.field, saved.es.config.field_seeds, saved.es.field.len()), (camper.to_vec(), 1, 6));
    assert!(header("control").get("field_files").is_none() && header("control")["config"].get("field").is_none());
    // The opponents are what the names say: the past centre under the rule, and the other coach.
    let (p, past) = (whole.champions.last().unwrap(), &whole.champions[4]);
    let journal: HashMap<u64, f64> = fs::read(dir.join("whole/s610091.journal")).unwrap().chunks_exact(16)
        .map(|r| (u64::from_le_bytes(r[..8].try_into().unwrap()), f64::from_le_bytes(r[8..].try_into().unwrap()))).collect();
    let words = |p: &Policy, f: &mut dyn FnMut(u64)| p.weights().iter().for_each(|w| f(w.to_bits()));
    let rivals = [ruled(true, past, Some(&Rules::parse("T"))), side(S42).unwrap(), super::control(true, past)];
    let mut met = [0; 3];
    for &s in &whole.fixture_seeds {
        let Some(&m) = journal.get(&key(p, past, s, &words)) else { continue };
        for (n, r) in met.iter_mut().zip(&rivals) { *n += (pair(&super::control(true, p), r, s) == m) as usize }
    }
    assert!(met[0] >= 3 && met[1] >= 2, "{met:?}");
    for (name, specs, same) in [("cut", &specs[..], true), ("other", &["U", specs[1]], false), ("none", &[], false)] {
        let cut = dir.join(name);
        fs::create_dir_all(&cut).unwrap();
        fs::copy(dir.join("whole/s610091.journal.json"), cut.join("s610091.journal.json")).unwrap();
        fs::write(cut.join("s610091.journal"), &fs::read(dir.join("whole/s610091.journal")).unwrap()[..16 * 30 + 5]).unwrap();
        let again = std::panic::catch_unwind(|| go(name, specs));
        assert_eq!(again.is_ok(), same, "{name}");
        if let Ok(s) = again { assert!(s.resumed_calls >= 30 && s.champions.iter().map(bits).eq(whole.champions.iter().map(bits))) }
    }
    fs::remove_dir_all(dir).unwrap()
}
