//! Training, saved files and held-out evaluation of the coach. One call is one colour-swapped fixture: two matches.
use crate::{coach, coach_joint, decide::Brain, journal::Journal, study::*, world::*};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sim_core::discovery::{EsConfig, EsReport, Policy, evolution_strategy};
use std::{collections::BTreeSet, path::Path, sync::{Mutex, atomic::{AtomicUsize, Ordering::Relaxed}}, time::Instant};

const FORMAT: &str = "rebuilt-coach";
const LEGACY_VERSION: u32 = 1;
const JOINT_VERSION: u32 = 2;
const USAGE: &str = "coach learn OUTDIR SEED                                           60,000 calls, joint coach, habits 1 and 1
coach es OUTDIR SEED CALLS [+hold=X] [+space=X] [+no-pairs] [+independent]
    both keep a journal: run a stopped command again to continue it. Any other seed, budget, mode, habits, physics or program is refused
coach eval A B SEED PAIRS [OUT.json]                              match seeds SEED..SEED+PAIRS, refused if A or B trained on them
coach smoke OUTDIR
coach parity SEED COUNT                                           fingerprints of recorded manual and zero matches
physics of learn, es and eval, for both sides, saved with every result: TRIAL26_MOVING_SHOTS, TRIAL26_COLLECT_SHOTS (0 or 1),
    TRIAL26_BRACE_DISTANCE, TRIAL26_BRACE_SPEED, TRIAL26_BRACE_RATIO, TRIAL26_CONTACT, TRIAL26_INTAKE, TRIAL26_PASS_ROLL in the environment
sides: coach:FILE.json[:N][+nopairs] | zero-joint | habits-joint | zero-joint-nopairs | habits-joint-nopairs | zero-coach | habits | manual | zero | any older side";

#[derive(Serialize, Deserialize)]
pub struct Saved {
    format: String,
    version: u32,
    actions: usize,
    width: usize,
    /// Present on version 2 joint coach files (`2 * ACTIONS` with pairs, `ACTIONS` for no-pairs control).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    policy_rows: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pairs: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pair_layout_version: Option<u32>,
    seed: u32,
    /// Starting weights, which training could change.
    habits: coach::Habits,
    /// The game it was trained in. Older files do not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    physics: Option<Physics>,
    budget_calls: usize,
    callback_calls: usize,
    training_calls: usize,
    selection_calls: usize,
    matches: usize,
    /// Calls answered by the journal of a stopped run. They count in the budget once.
    #[serde(default)]
    resumed_calls: usize,
    /// Determinism and colour checks, outside the budget.
    check_calls: usize,
    threads: usize,
    /// Of the finishing process only, when a run was continued.
    wall_seconds: f64,
    /// Every match seed of training and selection, so that evaluation can stay held out.
    fixture_seeds: BTreeSet<u32>,
    /// Founder, snapshots, then the submitted policy.
    champions: Vec<Policy>,
    es: EsReport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Legacy v1 independent per-robot coach (`ACTIONS` rows).
    Independent,
    /// v2 joint three-robot coach with evolvable pair interaction rows (`2 * ACTIONS` rows).
    Joint,
    /// v2 joint three-robot coach without pair rows (`ACTIONS` rows, `skipped_rows = ACTIONS`).
    JointNoPairs,
}

impl Mode {
    fn version(self) -> u32 {
        match self {
            Mode::Independent => LEGACY_VERSION,
            Mode::Joint | Mode::JointNoPairs => JOINT_VERSION,
        }
    }
    fn rows(self) -> usize {
        match self {
            Mode::Independent | Mode::JointNoPairs => ACTIONS,
            Mode::Joint => coach_joint::POLICY_ROWS,
        }
    }
    fn pairs(self) -> bool {
        matches!(self, Mode::Joint)
    }
    fn to_brain(self, policy: Policy, force_no_pairs: bool) -> Brain {
        match self {
            Mode::Independent => {
                assert!(!force_no_pairs, "+nopairs applies only to joint coaches");
                Brain::Coach(policy)
            }
            Mode::Joint => Brain::JointCoach { policy, pairs: !force_no_pairs },
            Mode::JointNoPairs => Brain::JointCoach { policy, pairs: false },
        }
    }
}

fn saved_mode(s: &Saved, path: &str) -> Mode {
    assert!(s.format == FORMAT, "{path}: not a {FORMAT} file");
    match s.version {
        LEGACY_VERSION => {
            assert!(!s.champions.is_empty() && s.champions.iter().all(|p| p.validate(ACTIONS, coach::WIDTH)), "{path}: layout differs");
            Mode::Independent
        }
        JOINT_VERSION => {
            let pairs = s.pairs.unwrap_or_else(|| panic!("{path}: missing pairs flag"));
            let mode = if pairs { Mode::Joint } else { Mode::JointNoPairs };
            let expected_rows = mode.rows();
            assert_eq!(s.policy_rows.unwrap_or(expected_rows), expected_rows, "{path}: policy_rows mismatch");
            assert_eq!(s.pair_layout_version.unwrap_or(coach_joint::PAIR_LAYOUT_VERSION), coach_joint::PAIR_LAYOUT_VERSION, "{path}: pair_layout_version mismatch");
            assert!(!s.champions.is_empty() && s.champions.iter().all(|p| p.validate(expected_rows, coach::WIDTH)), "{path}: layout differs");
            mode
        }
        v => panic!("{path}: unsupported {FORMAT} version {v}"),
    }
}

fn load(path: &str) -> (Saved, Mode) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s: Saved = serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mode = saved_mode(&s, path);
    (s, mode)
}

/// File, champion number and optional `+nopairs` ablation suffix of `coach:FILE.json[:N][+nopairs]`.
fn split(spec: &str) -> Option<(String, Option<usize>, bool)> {
    let (path, rest) = spec.strip_prefix("coach:")?.split_once(".json").expect("coach:FILE.json");
    let (rest, force_no_pairs) = match rest.strip_suffix("+nopairs") {
        Some(trimmed) => (trimmed, true),
        None => (rest, false),
    };
    let pick = rest.trim_start_matches(':');
    Some((format!("{path}.json"), (!pick.is_empty()).then(|| pick.parse().expect("champion number")), force_no_pairs))
}

pub fn side(s: &str) -> Option<Brain> {
    match s {
        "zero-coach" => return Some(Brain::Coach(coach::founder(coach::Habits::default()))),
        "habits" => return Some(Brain::Coach(coach::founder(coach::Habits { hold: 1., space: 1. }))),
        "zero-joint" => return Some(Brain::JointCoach { policy: coach_joint::founder(coach::Habits::default()), pairs: true }),
        "habits-joint" => return Some(Brain::JointCoach { policy: coach_joint::founder(coach::Habits { hold: 1., space: 1. }), pairs: true }),
        "zero-joint-nopairs" => return Some(Brain::JointCoach { policy: coach_joint::founder_no_pairs(coach::Habits::default()), pairs: false }),
        "habits-joint-nopairs" => return Some(Brain::JointCoach { policy: coach_joint::founder_no_pairs(coach::Habits { hold: 1., space: 1. }), pairs: false }),
        _ => {}
    }
    let (path, pick, force_no_pairs) = split(s)?;
    let (saved, mode) = load(&path);
    let list = saved.champions;
    Some(mode.to_brain(list[pick.unwrap_or(list.len() - 1)].clone(), force_no_pairs))
}

fn fixture(mode: Mode, p: &Policy, q: &Policy, seed: u32, physics: &Physics) -> f64 {
    margin(&mode.to_brain(p.clone(), false), &mode.to_brain(q.clone(), false), seed, physics)
}

/// The callback repeats itself, turns its sign with the sides and gives a policy nothing against itself.
fn check(mode: Mode, p: &Policy, q: &Policy, seed: u32, physics: &Physics) {
    let play = |p, q| fixture(mode, p, q, seed, physics);
    let m = play(p, q);
    assert_eq!(m, play(p, q), "a match does not repeat");
    assert_eq!(m, -play(q, p), "colours are not balanced");
    assert_eq!(play(p, p), 0.);
    assert_eq!(play(q, q), 0.);
}

fn founder_for(mode: Mode, habits: coach::Habits) -> Policy {
    match mode {
        Mode::Independent => coach::founder(habits),
        Mode::Joint => coach_joint::founder(habits),
        Mode::JointNoPairs => coach_joint::founder_no_pairs(habits),
    }
}

/// Changes with the rules of the game, the decisions of this kind of coach or the search.
fn fingerprint(mode: Mode, p: &Policy, physics: &Physics) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut add = |x: u64| {
        h = (h ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 29
    };
    let coach = mode.to_brain(p.clone(), false);
    let manual = Brain::Manual { passes: true };
    for (k, rival) in [&manual, &coach, &Brain::Forced(MARK), &Brain::Forced(PASS)].into_iter().enumerate() {
        for first in [&coach, &manual] {
            let seed = 634_900 + k as u32;
            let w = play(lineup(seed), seed, [first, rival], physics, false);
            w.score.iter().for_each(|s| add(*s as u64));
            w.bots.iter().map(|b| b.b.p).chain(w.balls.iter().map(|b| b.p)).for_each(|p| [p.x, p.y].iter().for_each(|x| add(x.to_bits())))
        }
    }
    let small = EsConfig { duels: 4, duel_seeds: 2, pools: 2, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(80, 0.) };
    let toy = evolution_strategy(Policy::new(2, 2), 1, &small, |p, q, s| p.score(0, &[0.5, s as f64 / 4e9]) - q.score(0, &[0.5, s as f64 / 4e9]));
    toy.champions.iter().flat_map(|p| p.weights()).for_each(|w| add(w.to_bits()));
    format!("{h:016x}")
}

pub fn train(path: &Path, seed: u32, config: &EsConfig, habits: coach::Habits, mode: Mode, physics: &Physics) -> Saved {
    let mut cfg = config.clone();
    if mode == Mode::JointNoPairs {
        cfg.skipped_rows = ACTIONS;
    }
    cfg.validate().unwrap();
    assert!(!path.exists(), "{} exists", path.display());
    let (calls, seeds, start) = (AtomicUsize::new(0), Mutex::new(BTreeSet::new()), Instant::now());
    let founder = founder_for(mode, habits);
    check(mode, &founder, &founder_for(mode, coach::Habits::default()), seed, physics);
    let about = json!({
        "seed": seed, "mode": format!("{mode:?}"), "habits": habits, "config": cfg, "physics": physics,
        "program": fingerprint(mode, &founder, physics),
    });
    let journal = Journal::open(path, &about, cfg.generation_cost().max(cfg.selection_calls()));
    let out = evolution_strategy(founder, seed, &cfg, |p, q, s| {
        seeds.lock().unwrap().insert(s);
        let m = journal.margin(p, q, s, || fixture(mode, p, q, s, physics));
        let n = calls.fetch_add(1, Relaxed) + 1;
        if n % 2000 == 0 {
            eprintln!("{n} of {} calls, {:.0} s", cfg.evaluations, start.elapsed().as_secs_f64())
        }
        m
    });
    let calls = calls.into_inner();
    assert_eq!(calls, cfg.evaluations, "calls differ from the budget");
    let is_joint = mode != Mode::Independent;
    let saved = Saved {
        format: FORMAT.into(),
        version: mode.version(),
        actions: ACTIONS,
        width: coach::WIDTH,
        policy_rows: is_joint.then_some(mode.rows()),
        pairs: is_joint.then_some(mode.pairs()),
        pair_layout_version: is_joint.then_some(coach_joint::PAIR_LAYOUT_VERSION),
        seed,
        habits,
        physics: Some(physics.clone()),
        budget_calls: cfg.evaluations,
        callback_calls: calls,
        training_calls: out.report.training_calls,
        selection_calls: out.report.selection_calls,
        matches: 2 * calls,
        resumed_calls: journal.resumed(),
        check_calls: 5,
        threads: rayon::current_num_threads(),
        wall_seconds: start.elapsed().as_secs_f64(),
        fixture_seeds: seeds.into_inner().unwrap(),
        champions: out.champions,
        es: out.report,
    };
    let part = path.with_extension("part");
    std::fs::write(&part, serde_json::to_vec(&saved).unwrap()).unwrap();
    std::fs::rename(&part, path).unwrap();
    let es = &saved.es;
    println!("physics: {}", physics.name());
    println!(
        "{mode:?}: {calls} calls ({} training, {} selection, {} from the journal), {} matches, {} seeds, {:.0} s on {} threads -> {}",
        es.training_calls, es.selection_calls, saved.resumed_calls, saved.matches, saved.fixture_seeds.len(), saved.wall_seconds, saved.threads, path.display()
    );
    for part in es.generations.chunks(es.generations.len().div_ceil(8)) {
        let mean = |f: fn(&sim_core::discovery::Generation) -> f64| part.iter().map(f).sum::<f64>() / part.len() as f64;
        println!(
            "  to call {}: spread {:.0} by duel, {:.0} by pool, drive {:.2}, centre size {:.2}",
            part.last().unwrap().at, mean(|g| g.spread[0]), mean(|g| g.spread[1]), mean(|g| g.drive), mean(|g| g.size)
        );
    }
    for (n, (name, m)) in es.finalists.iter().enumerate() {
        println!("  {name}: {m:+.1}{}", if n == es.chosen { " chosen" } else { "" })
    }
    saved
}

fn eval(args: &[String], brain: impl Fn(&str) -> Brain) {
    assert!(args.len() >= 4, "{USAGE}");
    let (base, n): (u32, u32) = (args[2].parse().expect("seed"), args[3].parse().expect("pairs"));
    assert!(n > 1);
    let physics = Physics::from_env();
    println!("physics: {}", physics.name());
    let mut trained = serde_json::Map::new();
    for (path, _, _) in args[..2].iter().filter_map(|s| split(s)) {
        let saved = load(&path).0;
        assert!(saved.fixture_seeds.range(base..base + n).next().is_none(), "{path}: trained on these seeds");
        if let Some(note) = physics_note(&path, saved.physics.as_ref(), &physics) {
            println!("{note}")
        }
        trained.insert(path, json!(saved.physics));
    }
    let list: Vec<u32> = (base..base + n).collect();
    let start = Instant::now();
    let mut r = compare_on(&format!("{} vs {}", args[0], args[1]), &brain(&args[0]), &brain(&args[1]), &list, &physics);
    r["physics"] = json!(physics);
    r["trained_in_physics"] = trained.into();
    r["seeds"] = json!([base, base + n - 1]);
    println!("  {:.1} s for {} matches", start.elapsed().as_secs_f64(), 2 * n);
    if let Some(out) = args.get(4) {
        std::fs::write(out, serde_json::to_string_pretty(&r).unwrap()).unwrap()
    }
}

fn physics_note(path: &str, trained: Option<&Physics>, now: &Physics) -> Option<String> {
    match trained {
        Some(p) if p == now => None,
        Some(p) => Some(format!("note: {path} was trained in other physics: {}", p.name())),
        None => Some(format!("note: {path} does not say in which physics it was trained")),
    }
}

/// Smallest real run. Checks exact spending, the saved file, that another number of threads changes nothing and that
/// a cut run ends the same.
fn smoke(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let config = EsConfig { duels: 4, duel_seeds: 2, pools: 2, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(80, 0.) };
    let habits = coach::Habits { hold: 1., space: 1. };
    let run = |threads: usize, cut: Option<&Path>| {
        let path = dir.join(format!("smoke-t{threads}{}.json", if cut.is_some() { "-cut" } else { "" }));
        for end in ["json", "journal", "journal.json"] {
            let _ = std::fs::remove_file(path.with_extension(end));
        }
        if let Some(from) = cut {
            std::fs::copy(from.with_extension("journal.json"), path.with_extension("journal.json")).unwrap();
            // In the middle of a record, as a killed process may leave it.
            std::fs::write(path.with_extension("journal"), &std::fs::read(from.with_extension("journal")).unwrap()[..16 * 37 + 5]).unwrap()
        }
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        let saved = pool.install(|| train(&path, 7, &config, habits, Mode::Joint, &Physics::default()));
        let (back, mode) = load(path.to_str().unwrap());
        assert_eq!(mode, Mode::Joint);
        assert!(back.champions == saved.champions && back.fixture_seeds == saved.fixture_seeds, "file does not round trip");
        assert!(back.training_calls + back.selection_calls == 80 && back.fixture_seeds.iter().all(|s| !(900_000..1_000_000).contains(s)));
        check(mode, back.champions.last().unwrap(), &back.champions[0], 11, &Physics::default());
        assert!(if cut.is_some() { back.resumed_calls >= 37 } else { back.resumed_calls == 0 });
        back.champions
    };
    let whole = run(4, None);
    assert_eq!(run(4, Some(&dir.join("smoke-t4.json"))), whole, "a cut changes the result");
    assert_eq!(run(1, None), whole, "threads change the result");
    println!("smoke ok")
}

/// One line per match, to compare with the program before the coach was added.
fn parity(base: u32, n: u32, brain: impl Fn(&str) -> Brain + Sync) {
    let rows: Vec<String> = (base..base + n).into_par_iter().map(|s| {
        let sides = [["manual", "zero"], ["zero", "manual"], ["manual", "manual"], ["zero", "zero"]][s as usize % 4];
        let w = play(lineup(s), s, [&brain(sides[0]), &brain(sides[1])], &Physics::default(), true);
        let text = serde_json::to_string(&json!([w.score, w.stats, w.log, w.frames])).unwrap();
        let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
        format!("{s} {sides:?} {:?} {hash:016x}", w.score)
    }).collect();
    println!("{}", rows.join("\n"))
}

pub fn run(args: &[String], brain: impl Fn(&str) -> Brain + Sync) {
    let number = |k: usize| args[k].parse::<u32>().expect("number");
    match args.first().map(String::as_str) {
        Some("learn" | "es") => {
            let learn = args[0] == "learn";
            assert!(args.len() == 3 && learn || args.len() >= 4 && !learn, "{USAGE}");
            let mut habits = coach::Habits::default();
            let mut mode = Mode::Joint;
            if learn {
                habits = coach::Habits { hold: 1., space: 1. }
            } else {
                for a in &args[4..] {
                    match a.as_str() {
                        "+no-pairs" => mode = Mode::JointNoPairs,
                        "+independent" => mode = Mode::Independent,
                        _ => {
                            let (k, v) = a.split_once('=').expect(USAGE);
                            let v: f64 = v.parse().expect("number");
                            assert!((0. ..=8.).contains(&v), "habits run from 0 to 8");
                            match k {
                                "+hold" => habits.hold = v,
                                "+space" => habits.space = v,
                                _ => panic!("unknown option {k}"),
                            }
                        }
                    }
                }
            }
            let calls = if learn { 60_000 } else { number(3) as usize };
            let dir = Path::new(&args[1]);
            std::fs::create_dir_all(dir).unwrap();
            let prefix = match mode {
                Mode::Joint => "coach",
                Mode::JointNoPairs => "coach-nopairs",
                Mode::Independent => "coach-ind",
            };
            train(&dir.join(format!("{prefix}-s{}.json", number(2))), number(2), &EsConfig::for_budget(calls, 0.), habits, mode, &Physics::from_env());
        }
        Some("eval") => eval(&args[1..], brain),
        Some("smoke") if args.len() == 2 => smoke(Path::new(&args[1])),
        Some("parity") if args.len() == 3 => parity(number(1), number(2), brain),
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_handles_legacy_and_nopairs_suffix() {
        assert_eq!(split("coach:a/b.json"), Some(("a/b.json".into(), None, false)));
        assert_eq!(split("coach:a/b.json:5"), Some(("a/b.json".into(), Some(5), false)));
        assert_eq!(split("coach:a/b.json:5+nopairs"), Some(("a/b.json".into(), Some(5), true)));
        assert_eq!(split("coach:a/b.json+nopairs"), Some(("a/b.json".into(), None, true)));
        assert_eq!(split("manual"), None);
    }

    #[test]
    fn side_recognizes_legacy_and_joint_founders() {
        assert!(matches!(side("zero-coach"), Some(Brain::Coach(_))));
        assert!(matches!(side("habits"), Some(Brain::Coach(_))));
        assert!(matches!(side("zero-joint"), Some(Brain::JointCoach { pairs: true, .. })));
        assert!(matches!(side("habits-joint"), Some(Brain::JointCoach { pairs: true, .. })));
        assert!(matches!(side("zero-joint-nopairs"), Some(Brain::JointCoach { pairs: false, .. })));
        assert!(matches!(side("habits-joint-nopairs"), Some(Brain::JointCoach { pairs: false, .. })));
    }

    #[test]
    fn eval_notes_other_training_physics() {
        let (usual, other) = (Physics::default(), Physics { moving_shots: false, ..Physics::default() });
        assert_eq!(physics_note("f", Some(&usual), &usual), None);
        assert!(physics_note("f", None, &usual).is_some());
        assert!(physics_note("f", Some(&other), &usual).unwrap().ends_with("moving_shots=false"));
        // Retained coaches have no physics field.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../policies/turret-joint/train/coach-s31.json");
        assert_eq!(load(root.to_str().unwrap()).0.physics, None);
    }

    #[test]
    fn saved_roundtrip_accepts_v1_and_v2() {
        let dir = std::env::temp_dir().join(format!("rebuilt-coach-cli-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let cfg = EsConfig::for_budget(80, 0.);
        let es = EsReport {
            config: cfg.clone(),
            weights: [0, 0],
            training_calls: 0,
            selection_calls: 0,
            generations: vec![],
            finalists: vec![],
            chosen: 0,
            lead: (0., 0.),
        };
        let make = |mode: Mode, p: Policy| Saved {
            format: FORMAT.into(),
            version: mode.version(),
            actions: ACTIONS,
            width: coach::WIDTH,
            policy_rows: (mode != Mode::Independent).then_some(mode.rows()),
            pairs: (mode != Mode::Independent).then_some(mode.pairs()),
            pair_layout_version: (mode != Mode::Independent).then_some(coach_joint::PAIR_LAYOUT_VERSION),
            seed: 1,
            habits: coach::Habits::default(),
            physics: None,
            budget_calls: 80,
            callback_calls: 0,
            training_calls: 0,
            selection_calls: 0,
            matches: 0,
            resumed_calls: 0,
            check_calls: 0,
            threads: 1,
            wall_seconds: 0.,
            fixture_seeds: BTreeSet::new(),
            champions: vec![p],
            es: es.clone(),
        };
        for (name, mode, p, expect_joint, expect_pairs) in [
            ("v1.json", Mode::Independent, coach::founder(coach::Habits::default()), false, false),
            ("v2.json", Mode::Joint, coach_joint::founder(coach::Habits::default()), true, true),
            ("v2np.json", Mode::JointNoPairs, coach_joint::founder_no_pairs(coach::Habits::default()), true, false),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, serde_json::to_vec(&make(mode, p)).unwrap()).unwrap();
            let spec = format!("coach:{}", path.display());
            let b = side(&spec).unwrap();
            match b {
                Brain::Coach(_) => assert!(!expect_joint),
                Brain::JointCoach { pairs, .. } => {
                    assert!(expect_joint);
                    assert_eq!(pairs, expect_pairs);
                }
                _ => panic!("unexpected brain"),
            }
            if mode == Mode::Joint {
                let b_ablate = side(&format!("{spec}+nopairs")).unwrap();
                assert!(matches!(b_ablate, Brain::JointCoach { pairs: false, .. }));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
