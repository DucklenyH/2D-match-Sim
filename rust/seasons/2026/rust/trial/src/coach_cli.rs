//! Training, saved files and held-out evaluation of the coach. One call is one colour-swapped fixture: two matches.
use crate::{climb, coach, coach_joint, decide::Brain, journal::{Journal, sha256}, study::*, world::*};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sim_core::discovery::{EsConfig, EsReport, Policy, evolution_strategy, evolution_strategy_in_field, probe};
use std::{collections::BTreeSet, path::Path, sync::{Mutex, atomic::{AtomicUsize, Ordering::Relaxed}}, time::Instant};

const FORMAT: &str = "rebuilt-coach";
const LEGACY_VERSION: u32 = 1;
const JOINT_VERSION: u32 = 2;
const USAGE: &str = "coach learn OUTDIR SEED                                           60,000 calls, joint coach, habits 1 and 1
coach es OUTDIR SEED CALLS [+hold=X] [+space=X] [+no-pairs] [+independent] [+field=SPEC ... [+field-share=N]]
coach es OUTDIR SEED CALLS +from=FILE.json [+train=climb]         start at the last champion of a joint coach, which has its own habits.
    train=climb changes only the single and the pair row of CLIMB
    with TRIAL26_ZONE_JOB=1 the coach gets the job of holding the rival zone: +zone-start=VALUE/HOLD/DARK/WEAK
    are its value at the start and what going on with it, a dark own hub and a slow shooter add. Side zone=START=coach:FILE.json plays it
    +paired: a run without that job passes over its random numbers, so that both meet the same opponents and share trial changes
    +field=SPEC puts a practice opponent in 2 (or +field-share=N) of the 4 pool fixtures of every generation. Give it once for each. SPEC is a
    plan (z2,o2 or z2: robot 2 holds the rival zone, climb::Plan), played by a past centre of this run, or side=SIDE (side=coach:FILE.json)
    The pool is half of the calls and a third of the directions. The final selection meets the field as well.
    A run without it and with the same seed and calls is its control: same fixtures and random changes
    both keep a journal: run a stopped command again to continue it. Any other seed, budget, mode, habits, physics or program is refused
coach eval A B SEED PAIRS [OUT.json]                              match seeds SEED..SEED+PAIRS, refused if A or B trained on them
coach smoke OUTDIR
coach zone-use FILE.json SEED START..                             how often trial changes of that coach hold the rival zone, by start
coach parity SEED COUNT                                           fingerprints of recorded manual and zero matches
physics of learn, es and eval, for both sides, saved with every result: TRIAL26_MOVING_SHOTS, TRIAL26_COLLECT_SHOTS (0 or 1),
    TRIAL26_BRACE_DISTANCE, TRIAL26_BRACE_SPEED, TRIAL26_BRACE_RATIO, TRIAL26_CONTACT, TRIAL26_INTAKE, TRIAL26_PASS_ROLL, TRIAL26_HIT_SHIFT, TRIAL26_CONTACT_RATE,
    TRIAL26_REACTION, TRIAL26_SHOOT, TRIAL26_HOPPER, TRIAL26_SPEED (multiples of the roster), TRIAL26_LOW, TRIAL26_MARK_ZONE, TRIAL26_TRENCH_FIX, TRIAL26_ZONE_JOB, TRIAL26_EQUAL_WAY in the environment
sides: coach:FILE.json[:N][+nopairs] | zero-joint | habits-joint | zero-joint-nopairs | habits-joint-nopairs | zero-coach | habits | manual | zero | any older side";

/// The finished joint coach a run started from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Origin {
    file: String,
    sha256: String,
    /// Which of its champions: always the last.
    champion: usize,
    /// Match seeds that file was trained on, its own origin included.
    fixture_seeds: BTreeSet<u32>,
}
/// Everything that defines a training run.
pub struct Plan {
    seed: u32,
    config: EsConfig,
    habits: coach::Habits,
    mode: Mode,
    physics: Physics,
    from: Option<(Policy, Origin)>,
    /// Train only these policy rows. The others keep every bit.
    rows: Option<Vec<usize>>,
    /// Starting weights of holding the rival zone, when this run adds the job.
    zone_start: Option<coach_joint::ZoneStart>,
    /// The run without that job in a pair of runs.
    paired: bool,
    /// One for each name in `config.field`.
    field: Vec<Foe>,
}
/// A practice opponent of a run.
pub enum Foe {
    /// A past centre of the run under this plan.
    Plan(climb::Plan),
    /// With the hash of its coach file, if it has one.
    Side(Brain, Option<String>),
}
fn foe(spec: &str, brain: &impl Fn(&str) -> Brain) -> Foe {
    let Some(name) = spec.strip_prefix("side=") else { return Foe::Plan(climb::Plan::parse(spec)) };
    let file = name.find("coach:").and_then(|n| split(&name[n..]));
    Foe::Side(brain(name), file.map(|(path, _, _)| sha256(&std::fs::read(path).unwrap())))
}
/// Of a run with the zone job, over the calls that this process played, those against the field left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct ZoneUse {
    calls: usize,
    calls_with_job: usize,
    /// Mean robot-seconds per match, both sides together.
    seconds: f64,
}
fn origin(path: &str) -> (Policy, Origin) {
    let (s, mode) = load(path);
    assert_eq!(mode, Mode::Joint, "{path}: +from takes a joint coach with pairs");
    let champion = s.champions.len() - 1;
    let sha256 = sha256(&std::fs::read(path).unwrap());
    (s.champions[champion].clone(), Origin { file: path.into(), sha256, champion, fixture_seeds: s.seen() })
}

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
    /// The coach whose weights this run started from. `habits` is zero then: nothing was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<Origin>,
    /// The only policy rows that were trained, if not all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trained_rows: Option<Vec<usize>>,
    /// Starting weights of holding the rival zone, if this run added that job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zone_start: Option<coach_joint::ZoneStart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zone_use: Option<ZoneUse>,
    /// SHA-256 of the file of every practice opponent that has one. Their names and share are in `es.config`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    field_files: Option<Vec<Option<String>>>,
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
impl Saved {
    /// Every match seed that shaped these policies, the source's included.
    fn seen(&self) -> BTreeSet<u32> {
        self.fixture_seeds.iter().chain(self.from.iter().flat_map(|o| &o.fixture_seeds)).copied().collect()
    }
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
            // Two more when the coach can hold the rival zone.
            let zone = pairs && s.policy_rows == Some(mode.rows() + 2);
            let expected_rows = mode.rows() + if zone { 2 } else { 0 };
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
/// The same, and the robot-seconds per match of holding a rival zone.
fn zone_fixture(p: &Policy, q: &Policy, seed: u32, physics: &Physics) -> (f64, f64) {
    let brain = |p: &Policy| Mode::Joint.to_brain(p.clone(), false);
    let [x, y] = pair(&brain(p), &brain(q), seed, physics);
    let m = (x.score[0] - x.score[1] + y.score[1] - y.score[0]) as f64 / 2.;
    (m, [x, y].iter().flat_map(|w| &w.deeds).map(|d| d.zone_seconds).sum::<f64>() / 2.)
}
/// Trial changes of the training's size around a coach that was given the zone job with each start value.
fn zone_use(path: &str, seed: u32, starts: &[coach_joint::ZoneStart]) {
    let physics = Physics { zone_job: true, ..Physics::from_env() };
    let (p, _) = origin(path);
    println!("physics: {}", physics.name());
    for &start in starts {
        let p = coach_joint::with_zone_rows(&p, start);
        let at = |s: u32| 631_000 + s % 3_900;
        let idle: Vec<f64> = (0..48).into_par_iter().map(|k| zone_fixture(&p, &p, at(seed + k), &physics).1).collect();
        let all = Mutex::new(vec![]);
        let (signal, noise) = probe(&p, seed, EsConfig::for_budget(80, 0.).sigma, false, 32, 4, |p, q, s| {
            let (m, z) = zone_fixture(p, q, at(s), &physics);
            all.lock().unwrap().push(z);
            m
        });
        let all = all.into_inner().unwrap();
        let share = |v: &[f64]| 100. * v.iter().filter(|z| **z > 0.).count() as f64 / v.len() as f64;
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        println!("start {start:?}: unchanged coach holds the zone in {:.0}% of fixtures, {:.1} s per match; trial changes in {:.0}%, {:.1} s; a trial change is worth {signal:.0} points, noise {noise:.0}",
            share(&idle), mean(&idle), share(&all), mean(&all));
    }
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
    let mut rivals = vec![&manual, &coach, &Brain::Forced(MARK), &Brain::Forced(PASS)];
    // At the start the coach itself may never hold the zone.
    let holder = Brain::Climber { policy: p.clone(), pairs: true, plan: crate::climb::Plan::parse("z2") };
    if physics.zone_job {
        rivals.push(&holder)
    }
    for (k, rival) in rivals.into_iter().enumerate() {
        for first in [&coach, &manual] {
            let seed = 634_900 + k as u32;
            let w = play(lineup_in(seed, physics), seed, [first, rival], physics, false);
            w.score.iter().for_each(|s| add(*s as u64));
            w.bots.iter().map(|b| b.b.p).chain(w.balls.iter().map(|b| b.p)).for_each(|p| [p.x, p.y].iter().for_each(|x| add(x.to_bits())))
        }
    }
    let small = EsConfig { duels: 4, duel_seeds: 2, pools: 2, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(80, 0.) };
    let toy = evolution_strategy(Policy::new(2, 2), 1, &small, |p, q, s| p.score(0, &[0.5, s as f64 / 4e9]) - q.score(0, &[0.5, s as f64 / 4e9]));
    toy.champions.iter().flat_map(|p| p.weights()).for_each(|w| add(w.to_bits()));
    format!("{h:016x}")
}

pub fn train(path: &Path, plan: Plan) -> Saved {
    let Plan { seed, config: mut cfg, habits, mode, physics, from, rows, zone_start, paired, field } = plan;
    let physics = &physics;
    assert!(from.is_none() || mode == Mode::Joint && habits == coach::Habits::default(), "+from takes no other mode and no habits");
    assert!(rows.is_none() || from.is_some(), "+train needs +from");
    if mode == Mode::JointNoPairs {
        cfg.skipped_rows = ACTIONS;
    }
    if paired {
        assert!(from.is_some() && !physics.zone_job, "+paired is for the run without the zone job, with +from");
        cfg.skipped_rows = coach_joint::ZONE_ROWS.len();
    }
    cfg.validate().unwrap();
    assert_eq!(field.len(), cfg.field.len());
    assert!(mode == Mode::Joint || !field.iter().any(|f| matches!(f, Foe::Plan(_))), "a plan in the field is for a joint coach with pairs");
    assert!(!path.exists(), "{} exists", path.display());
    let (calls, seeds, start) = (AtomicUsize::new(0), Mutex::new(BTreeSet::new()), Instant::now());
    let (mut founder, from) = from.map_or_else(|| (founder_for(mode, habits), None), |(p, o)| (p, Some(o)));
    let had = coach_joint::has_zone_rows(&founder);
    assert!(!had || physics.zone_job, "the source holds the rival zone: TRIAL26_ZONE_JOB=1");
    assert!(!physics.zone_job || from.is_some(), "TRIAL26_ZONE_JOB=1 needs +from");
    assert_eq!(zone_start.is_some(), physics.zone_job && !had, "+zone-start belongs to a run that adds the zone job");
    if let Some(start) = zone_start {
        founder = coach_joint::with_zone_rows(&founder, start)
    }
    let played = Mutex::new(ZoneUse::default());
    check(mode, &founder, &founder_for(mode, coach::Habits::default()), seed, physics);
    let mut about = json!({
        "seed": seed, "mode": format!("{mode:?}"), "habits": habits, "config": cfg, "physics": physics,
        "program": fingerprint(mode, &founder, physics),
    });
    if let Some(o) = &from {
        about["from"] = json!({"sha256": o.sha256, "champion": o.champion})
    }
    if let Some(x) = zone_start {
        about["zone_start"] = json!(x)
    }
    if let Some(r) = &rows {
        about["trained_rows"] = json!(r)
    }
    // The names and the share are in `config`.
    let field_files = (!field.is_empty()).then(|| field.iter().map(|f| if let Foe::Side(_, hash) = f { hash.clone() } else { None }).collect::<Vec<_>>());
    if let Some(f) = &field_files {
        about["field_files"] = json!(f);
        println!("practice opponents in {} of {} pool fixtures: {}", cfg.field_seeds, cfg.pool_seeds, cfg.field.join(" | "))
    }
    // A plan may send a robot to the rival zone. Coaches without the rows for that job play as if it did not exist.
    let field_physics = Physics { zone_job: true, ..physics.clone() };
    // With chosen rows the search sees a policy of those rows alone.
    let whole = |p: &Policy| rows.as_ref().map_or_else(|| p.clone(), |r| founder.with_rows(r, p));
    let begin = rows.as_ref().map_or_else(|| founder.clone(), |r| founder.rows(r));
    let journal = Journal::open(path, &about, cfg.generation_cost().max(cfg.selection_calls()));
    let out = evolution_strategy_in_field(begin, seed, &cfg, |p, q, opponent, s| {
        seeds.lock().unwrap().insert(s);
        // No seed is both with and without the field, so the journal need not say.
        let m = journal.margin(p, q, s, || {
            if let Some(k) = opponent {
                let plan;
                let rival = match &field[k] {
                    Foe::Plan(x) => { plan = climb::under(whole(q), *x); &plan }
                    Foe::Side(b, _) => b,
                };
                return margin(&mode.to_brain(whole(p), false), rival, s, &field_physics);
            }
            if !physics.zone_job {
                return fixture(mode, &whole(p), &whole(q), s, physics);
            }
            let (m, z) = zone_fixture(&whole(p), &whole(q), s, physics);
            let mut u = played.lock().unwrap();
            u.calls += 1;
            u.calls_with_job += (z > 0.) as usize;
            u.seconds += (z - u.seconds) / u.calls as f64;
            m
        });
        let n = calls.fetch_add(1, Relaxed) + 1;
        if n % 2000 == 0 {
            eprintln!("{n} of {} calls, {:.0} s", cfg.evaluations, start.elapsed().as_secs_f64())
        }
        m
    });
    let calls = calls.into_inner();
    assert_eq!(calls, cfg.evaluations, "calls differ from the budget");
    let champions = out.champions.iter().map(whole).collect();
    let is_joint = mode != Mode::Independent;
    let saved = Saved {
        format: FORMAT.into(),
        version: mode.version(),
        actions: ACTIONS,
        width: coach::WIDTH,
        policy_rows: is_joint.then_some(mode.rows() + if physics.zone_job { 2 } else { 0 }),
        pairs: is_joint.then_some(mode.pairs()),
        pair_layout_version: is_joint.then_some(coach_joint::PAIR_LAYOUT_VERSION),
        seed,
        habits,
        physics: Some(physics.clone()),
        from,
        trained_rows: rows,
        zone_start,
        zone_use: physics.zone_job.then(|| played.into_inner().unwrap()),
        field_files,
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
        champions,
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
    if let Some(u) = saved.zone_use {
        println!("  the rival zone was held in {} of {} played calls, {:.1} robot-seconds per match", u.calls_with_job, u.calls, u.seconds)
    }
    for line in es.field_lines() { println!("  {line}") }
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
        assert!(saved.seen().range(base..base + n).next().is_none(), "{path}: trained on these seeds");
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
        let plan = Plan { seed: 7, config: config.clone(), habits, mode: Mode::Joint, physics: Physics::default(), from: None, rows: None, zone_start: None, paired: false, field: vec![] };
        let saved = pool.install(|| train(&path, plan));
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
    // Two stages: climb rows alone, then every row, each from the one before.
    let source = dir.join("smoke-t4.json");
    let stage = |name: &str, from: &Path, rows: Option<Vec<usize>>| {
        let path = dir.join(name);
        for end in ["json", "journal", "journal.json"] {
            let _ = std::fs::remove_file(path.with_extension(end));
        }
        let from = Some(origin(from.to_str().unwrap()));
        let plan = Plan { seed: 8, config: config.clone(), habits: coach::Habits::default(), mode: Mode::Joint, physics: Physics::default(), from, rows, zone_start: None, paired: false, field: vec![] };
        rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap().install(|| train(&path, plan));
        (load(path.to_str().unwrap()).0, path)
    };
    let (climb, path) = stage("smoke-climb.json", &source, Some(coach_joint::CLIMB_ROWS.to_vec()));
    let start = whole.last().unwrap();
    let bits = |p: &Policy, rows: &[usize]| p.rows(rows).weights().iter().map(|w| w.to_bits()).collect::<Vec<_>>();
    let others: Vec<usize> = (0..coach_joint::POLICY_ROWS).filter(|r| !coach_joint::CLIMB_ROWS.contains(r)).collect();
    assert!(climb.champions.iter().all(|p| bits(p, &others) == bits(start, &others)), "another row changed");
    for r in coach_joint::CLIMB_ROWS {
        assert_ne!(bits(climb.champions.last().unwrap(), &[r]), bits(start, &[r]), "a climb row did not train")
    }
    let (all, _) = stage("smoke-from.json", &path, None);
    assert_eq!(all.champions[0], *climb.champions.last().unwrap());
    assert_ne!(bits(all.champions.last().unwrap(), &others), bits(start, &others));
    let first = load(source.to_str().unwrap()).0.fixture_seeds;
    assert!([&first, &climb.fixture_seeds, &all.fixture_seeds].iter().all(|s| all.seen().is_superset(s)), "training seeds are missing");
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
            let (mut from, mut rows, mut named) = (None, None, false);
            let (mut zone_start, mut paired) = (None, false);
            let (mut names, mut share) = (vec![], None);
            if learn {
                habits = coach::Habits { hold: 1., space: 1. }
            } else {
                for a in &args[4..] {
                    match a.as_str() {
                        "+no-pairs" => mode = Mode::JointNoPairs,
                        "+independent" => mode = Mode::Independent,
                        "+train=climb" => rows = Some(coach_joint::CLIMB_ROWS.to_vec()),
                        "+paired" => paired = true,
                        _ if a.starts_with("+field=") => names.push(a[7..].to_string()),
                        _ if a.starts_with("+field-share=") => share = Some(a[13..].parse().expect("number of fixtures")),
                        _ if a.starts_with("+zone-start=") => {
                            zone_start = Some(coach_joint::zone_values(&a[12..]))
                        }
                        _ if a.starts_with("+from=") => assert!(from.replace(origin(&a[6..])).is_none(), "one +from only"),
                        _ => {
                            named = true;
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
            assert!(from.is_none() || !named, "+from cannot be combined with +hold or +space: the source has learned its own");
            let calls = if learn { 60_000 } else { number(3) as usize };
            let dir = Path::new(&args[1]);
            std::fs::create_dir_all(dir).unwrap();
            let prefix = match mode {
                Mode::Joint => "coach",
                Mode::JointNoPairs => "coach-nopairs",
                Mode::Independent => "coach-ind",
            };
            assert!(share.is_none() || !names.is_empty(), "+field-share needs +field");
            let field = names.iter().map(|s| foe(s, &brain)).collect();
            let mut config = EsConfig::for_budget(calls, 0.);
            if !names.is_empty() {
                config = config.with_field(names, share.unwrap_or(2))
            }
            train(&dir.join(format!("{prefix}-s{}.json", number(2))), Plan { seed: number(2), config, habits, mode, physics: Physics::from_env(), from, rows, zone_start, paired, field });
        }
        Some("eval") => eval(&args[1..], brain),
        Some("smoke") if args.len() == 2 => smoke(Path::new(&args[1])),
        Some("zone-use") if args.len() > 3 => zone_use(&args[1], number(2), &args[3..].iter().map(|x| coach_joint::zone_values(x)).collect::<Vec<_>>()),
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
    fn climb_rows_are_cut_out_and_put_back_exactly() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../policies/turret-joint/train/coach-s31.json");
        let (p, o) = origin(path.to_str().unwrap());
        assert_eq!((o.champion, o.fixture_seeds.len() > 1000, o.sha256.len()), (13, true, 64));
        assert_eq!(coach_joint::CLIMB_ROWS.map(|r| NAMES[r % ACTIONS]), ["climb"; 2]);
        let part = p.rows(&coach_joint::CLIMB_ROWS);
        assert_eq!(p.with_rows(&coach_joint::CLIMB_ROWS, &part), p);
        let blank = p.with_rows(&coach_joint::CLIMB_ROWS, &Policy::new(2, coach::WIDTH));
        let width = 3 * coach::WIDTH + 5;
        for (r, (a, b)) in p.weights().chunks(width).zip(blank.weights().chunks(width)).enumerate() {
            let same = a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits());
            assert_eq!(same, !coach_joint::CLIMB_ROWS.contains(&r), "row {r}");
        }
    }

    /// A finished coach takes the zone job, trains, is cut, resumes to the same end, and names its start and source.
    #[test]
    fn a_finished_coach_goes_on_with_the_zone_job() {
        let dir = std::env::temp_dir().join(format!("rebuilt-zone-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../policies/turret-joint/train/coach-s31.json");
        let config = EsConfig { duels: 4, duel_seeds: 2, pools: 2, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(56, 0.) };
        let physics = Physics { zone_job: true, trench_fix: true, ..Physics::default() };
        let run = |name: &str, start: Option<coach_joint::ZoneStart>| {
            let from = Some(origin(source.to_str().unwrap()));
            let plan = Plan { seed: 9, config: config.clone(), habits: coach::Habits::default(), mode: Mode::Joint, physics: physics.clone(), from, rows: None, zone_start: start, paired: false, field: vec![] };
            train(&dir.join(name), plan);
            load(dir.join(name).to_str().unwrap()).0
        };
        let start = Some([-2., 8., 0., 0.]);
        let whole = run("whole.json", start);
        let (old, o) = origin(source.to_str().unwrap());
        assert_eq!((whole.zone_start, whole.policy_rows, whole.physics.as_ref()), (start, Some(28), Some(&physics)));
        assert_eq!(whole.from.as_ref().unwrap().sha256, o.sha256);
        assert_eq!(whole.zone_use.unwrap().calls, 56);
        for seed in 631_010..631_014 {
            assert_eq!(fixture(Mode::Joint, &whole.champions[0], &old, seed, &physics), 0., "the start plays differently");
        }
        let header: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("whole.journal.json")).unwrap()).unwrap();
        assert_eq!((&header["zone_start"], &header["from"]["sha256"]), (&json!([-2., 8., 0., 0.]), &json!(o.sha256)));
        // Cut inside a record. Another start is refused, the same one ends the same.
        std::fs::copy(dir.join("whole.journal.json"), dir.join("cut.journal.json")).unwrap();
        std::fs::write(dir.join("cut.journal"), &std::fs::read(dir.join("whole.journal")).unwrap()[..16 * 25 + 5]).unwrap();
        let other = || run("cut.json", Some([-1., 8., 0., 0.]));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(other)).is_err());
        let cut = run("cut.json", start);
        assert!(cut.champions == whole.champions && cut.resumed_calls >= 25);
        // Its own file is a source with the rows.
        assert!(coach_joint::has_zone_rows(&origin(dir.join("whole.json").to_str().unwrap()).0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The field is trained against, recorded, kept by a resumed run and refused when it differs.
    #[test]
    fn practice_opponents_are_part_of_the_run() {
        let dir = std::env::temp_dir().join(format!("rebuilt-field-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../policies/turret-joint/train");
        let source = root.join("coach-s31.json").to_str().unwrap().to_string();
        let other = format!("side=coach:{}", root.join("coach-s35.json").display());
        let plan = |specs: &[&str]| {
            let c = EsConfig { duels: 2, duel_seeds: 1, pools: 2, pool_seeds: 2, snapshots: 4, selection_share: 0.72, ..EsConfig::for_budget(84, 0.) };
            let config = if specs.is_empty() { c } else { c.with_field(specs.iter().map(|s| s.to_string()).collect(), 1) };
            let field = specs.iter().map(|s| foe(s, &|n: &str| side(n).unwrap())).collect();
            let physics = Physics { trench_fix: true, ..Physics::default() };
            Plan { seed: 9, config, habits: coach::Habits::default(), mode: Mode::Joint, physics, from: Some(origin(&source)), rows: None, zone_start: None, paired: false, field }
        };
        let specs = ["z2", other.as_str()];
        let whole = train(&dir.join("whole.json"), plan(&specs));
        let control = train(&dir.join("control.json"), plan(&[]));
        assert_eq!((whole.callback_calls, whole.training_calls), (84, control.training_calls));
        // All fixtures of the training, and the four of the shorter round robin.
        assert_eq!(whole.fixture_seeds.intersection(&control.fixture_seeds).count(), 4 * 3 + 4);
        assert_ne!(whole.champions[4], control.champions[4]);
        // The coach has not got the job, its opponent holds the zone.
        assert_eq!((whole.policy_rows, &whole.zone_use), (Some(26), &None));
        let held = play(lineup(631_020), 631_020, [&Mode::Joint.to_brain(whole.champions[5].clone(), false), &climb::under(whole.champions[4].clone(), climb::Plan::parse("z2"))],
            &Physics { zone_job: true, ..Physics::default() }, false);
        assert!(held.deeds[0].zone_seconds == 0. && held.deeds[1].zone_seconds > 60.);
        let header = |name: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(dir.join(name)).unwrap()).unwrap() };
        let hash = sha256(&std::fs::read(root.join("coach-s35.json")).unwrap());
        let (a, b) = (header("whole.journal.json"), header("control.journal.json"));
        assert_eq!((&a["config"]["field"], &a["field_files"]), (&json!(specs), &json!([null, hash])));
        assert!(b.get("field_files").is_none() && b["config"].get("field").is_none());
        let saved = load(dir.join("whole.json").to_str().unwrap()).0;
        assert_eq!((saved.es.config.field_seeds, saved.es.field.len(), saved.field_files), (1, 6, Some(vec![None, Some(hash)])));
        for (name, specs, same) in [("cut", &specs[..], true), ("other", &["z2,o2", specs[1]], false), ("none", &[], false)] {
            std::fs::copy(dir.join("whole.journal.json"), dir.join(format!("{name}.journal.json"))).unwrap();
            std::fs::write(dir.join(format!("{name}.journal")), &std::fs::read(dir.join("whole.journal")).unwrap()[..16 * 30 + 5]).unwrap();
            let again = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| train(&dir.join(format!("{name}.json")), plan(specs))));
            assert_eq!(again.is_ok(), same, "{name}");
            if let Ok(s) = again { assert!(s.resumed_calls >= 30 && s.champions == whole.champions) }
        }
        std::fs::remove_dir_all(&dir).unwrap();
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
            field: vec![],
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
            from: None,
            trained_rows: None,
            zone_start: None,
            zone_use: None,
            field_files: None,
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
