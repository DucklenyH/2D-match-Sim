//! Training, held-out evaluation and checks for the drive coach.
//! One callback call is one colour-balanced fixture: two matches.
use crate::{Side, average, coach, mean_ci, rules, world::*};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sim_core::discovery::{
    Challenge, Config, EsConfig, EsReport, Policy, Report, Spending, check_callback, evolution_strategy, incubate, probe,
};
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

const FORMAT: &str = "dunk-coach";
const VERSION: u32 = 1;
const USAGE: &str = "coach learn OUTDIR SEED
coach train joint|independent|both OUTDIR SEED EVALUATIONS [+hold=X] [+space=X] [rule=value]
coach es full|linear-first|independent OUTDIR SEED EVALUATIONS [+hold=X] [+space=X] [rule=value]
coach probe FILE.json|zero SIGMA DIRECTIONS SEEDS
coach eval A SEED PAIRS [vs=B] [rule=value]
coach compare SEED PAIRS JOINT INDEPENDENT [JOINT INDEPENDENT ...] [vs=B] [rule=value]
coach trace A B SEED [rule=value]
coach smoke [OUTDIR]
sides: coach:FILE.json[:N|:bias|:nopairs] | zero-joint | zero-independent | publicmanual | any duel side";

#[derive(Serialize, Deserialize)]
struct Saved {
    format: String,
    version: u32,
    /// "joint" or "independent".
    mode: String,
    actions: usize,
    width: usize,
    seed: u32,
    rules: Vec<String>,
    /// Starting weights, which training could change.
    #[serde(default)]
    habits: coach::Habits,
    config: Config,
    budget_evaluations: usize,
    callback_calls: usize,
    matches: usize,
    /// Determinism and colour checks, outside the budget.
    check_calls: usize,
    check_matches: usize,
    threads: usize,
    wall_seconds: f64,
    /// Wall time times threads, not a measured CPU time.
    cpu_seconds_upper_bound: f64,
    /// Every match seed the search saw, so evaluation can stay held out.
    fixture_seeds: BTreeSet<u32>,
    champions: Vec<Policy>,
    report: Report,
    /// Set when the evolution strategy made the file. `config` and `report` then hold only the call counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    es: Option<EsReport>,
}

fn kinds(joint: bool) -> usize {
    if joint { 2 * A } else { A }
}
fn mode(joint: bool) -> &'static str {
    if joint { "joint" } else { "independent" }
}
fn zero(joint: bool) -> Policy {
    Policy::new(kinds(joint), coach::WIDTH)
}

fn load(path: &str) -> (Saved, bool) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s: Saved = serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(s.format == FORMAT && s.version == VERSION, "{path}: not a {FORMAT} version {VERSION} file");
    assert!(s.mode == "joint" || s.mode == "independent", "{path}: unknown mode {}", s.mode);
    let joint = s.mode == "joint";
    assert!(s.width == coach::WIDTH && s.actions == kinds(joint), "{path}: layout differs from this build");
    assert!(!s.champions.is_empty() && s.champions.iter().all(|p| p.validate(s.actions, s.width)), "{path}: bad policy");
    (s, joint)
}

/// The same policy with every interaction row zeroed. A diagnostic, not the retrained control.
fn without_pairs(p: &Policy) -> Policy {
    let mut v = serde_json::to_value(p).unwrap();
    let start = A * (3 * coach::WIDTH + 5);
    for w in &mut v["weights"].as_array_mut().unwrap()[start..] {
        *w = json!(0.);
    }
    serde_json::from_value(v).unwrap()
}

fn split_spec(rest: &str) -> (String, &str) {
    let (path, pick) = rest.split_once(".json").expect("coach:FILE.json");
    (format!("{path}.json"), pick.trim_start_matches(':'))
}

/// Coach sides. Returns None for the legacy side names.
pub(crate) fn side(s: &str) -> Option<Side> {
    match s {
        "publicmanual" => return Some(Side::PublicManual),
        "zero-joint" => return Some(Side::Coach(zero(true), true)),
        "zero-independent" => return Some(Side::Coach(zero(false), false)),
        _ => {}
    }
    let (path, pick) = split_spec(s.strip_prefix("coach:")?);
    let (saved, joint) = load(&path);
    let last = saved.champions.last().unwrap();
    let p = match pick {
        "" => last.clone(),
        "bias" => last.bias_only(),
        "nopairs" => {
            assert!(joint, "nopairs needs a joint policy");
            without_pairs(last)
        }
        n => saved.champions[n.parse::<usize>().expect("champion index")].clone(),
    };
    Some(Side::Coach(p, joint))
}

/// Colour-balanced margin of p over q.
fn fixture(p: &Policy, q: &Policy, joint: bool, seed: u32, r: Rules) -> f64 {
    let g = crate::play(Brain::Coach(p, joint), Brain::Coach(q, joint), seed, r).score();
    let h = crate::play(Brain::Coach(q, joint), Brain::Coach(p, joint), seed, r).score();
    (g[0] - g[1] + h[1] - h[0]) / 2.
}

/// Options that are rules. Everything else is rejected rather than ignored.
fn rule_args(args: &[String]) -> Vec<String> {
    let mut out: Vec<String> = args.to_vec();
    assert!(out.iter().all(|a| a.contains('=') && !a.starts_with("off=") && !a.contains(',')), "expected rule=value, got {out:?}");
    out.sort();
    out
}

/// A stopped run leaves no half-written result behind.
fn store(path: &Path, saved: &Saved) {
    let part = path.with_extension("part");
    std::fs::write(&part, serde_json::to_vec(saved).unwrap()).unwrap();
    std::fs::rename(&part, path).unwrap();
}

fn train_one(joint: bool, path: &Path, seed: u32, config: &Config, rule_list: &[String], habits: coach::Habits) -> Saved {
    let r = rules(rule_list);
    let calls = AtomicUsize::new(0);
    let seeds = Mutex::new(BTreeSet::new());
    let evaluate = |p: &Policy, q: &Policy, s: u32| {
        calls.fetch_add(1, Ordering::Relaxed);
        seeds.lock().unwrap().insert(s);
        fixture(p, q, joint, s, r)
    };
    let start = Instant::now();
    check_callback(&zero(joint), &zero(joint), &[seed], |p, q, s| fixture(p, q, joint, s, r)).unwrap();
    let result = incubate(coach::founder(joint, habits), seed, config, evaluate);
    let wall = start.elapsed().as_secs_f64();
    let calls = calls.into_inner();
    assert_eq!(calls, config.evaluations, "callback calls differ from the budget");
    assert_eq!(result.report.spending.total(), config.evaluations, "reported spending differs from the budget");
    let threads = rayon::current_num_threads();
    let saved = Saved {
        format: FORMAT.into(),
        version: VERSION,
        mode: mode(joint).into(),
        actions: kinds(joint),
        width: coach::WIDTH,
        seed,
        rules: rule_list.to_vec(),
        habits,
        config: config.clone(),
        budget_evaluations: config.evaluations,
        callback_calls: calls,
        matches: 2 * calls,
        // check_callback makes five calls per seed.
        check_calls: 5,
        check_matches: 10,
        threads,
        wall_seconds: wall,
        cpu_seconds_upper_bound: wall * threads as f64,
        fixture_seeds: seeds.into_inner().unwrap(),
        champions: result.champions,
        report: result.report,
        es: None,
    };
    store(path, &saved);
    println!(
        "{}: {} calls, {} matches, {wall:.0} s on {threads} threads, {} champions -> {}",
        saved.mode, calls, saved.matches, saved.champions.len(), path.display()
    );
    saved
}

/// Habits and rules from the trailing options.
fn start_args(args: &[String]) -> (coach::Habits, Vec<String>) {
    let (start, rest): (Vec<String>, Vec<String>) = args.iter().cloned().partition(|a| a.starts_with('+'));
    let mut habits = coach::Habits::default();
    for a in &start {
        let (k, v) = a[1..].split_once('=').expect("+hold=X or +space=X");
        let v: f64 = v.parse().expect("number");
        assert!((0. ..=8.).contains(&v), "habits run from 0 to 8");
        match k {
            "hold" => habits.hold = v,
            "space" => habits.space = v,
            _ => panic!("unknown habit {k}"),
        }
    }
    (habits, rule_args(&rest))
}

fn train(args: &[String]) {
    assert!(args.len() >= 4, "{USAGE}");
    let arms: &[bool] = match args[0].as_str() {
        "joint" => &[true],
        "independent" => &[false],
        "both" => &[true, false],
        x => panic!("unknown arm {x}"),
    };
    let dir = PathBuf::from(&args[1]);
    let seed: u32 = args[2].parse().expect("seed");
    let config = Config::for_budget(args[3].parse().expect("evaluations"));
    config.validate().unwrap();
    let (habits, rule_list) = start_args(&args[4..]);
    std::fs::create_dir_all(&dir).unwrap();
    let paths: Vec<PathBuf> = arms.iter().map(|&j| dir.join(format!("{}-s{seed}.json", mode(j)))).collect();
    for p in &paths {
        assert!(!p.exists(), "{} exists", p.display());
    }
    for (&joint, path) in arms.iter().zip(&paths) {
        train_one(joint, path, seed, &config, &rule_list, habits);
    }
}

/// Coach trained by the evolution strategy, saved in the usual file format. `independent` is `full` without pair rows.
fn train_es(args: &[String]) {
    assert!(args.len() >= 4, "{USAGE}");
    let (joint, share) = match args[0].as_str() {
        "full" => (true, 0.),
        "linear-first" => (true, 0.5),
        "independent" => (false, 0.),
        x => panic!("unknown arm {x}"),
    };
    let dir = PathBuf::from(&args[1]);
    let seed: u32 = args[2].parse().expect("seed");
    let config = es_config(joint, args[3].parse().expect("evaluations"), share);
    config.validate().unwrap();
    let (habits, rule_list) = start_args(&args[4..]);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}-s{seed}.json", mode(joint)));
    assert!(!path.exists(), "{} exists", path.display());
    es_one(joint, &path, seed, &config, &rule_list, habits);
}

/// Without pair rows, the random numbers for them are passed over, so a seed means the same run in both modes.
fn es_config(joint: bool, evaluations: usize, linear_share: f64) -> EsConfig {
    EsConfig { skipped_rows: kinds(true) - kinds(joint), ..EsConfig::for_budget(evaluations, linear_share) }
}

fn es_one(joint: bool, path: &Path, seed: u32, config: &EsConfig, rule_list: &[String], habits: coach::Habits) -> Saved {
    let r = rules(rule_list);
    let calls = AtomicUsize::new(0);
    let seeds = Mutex::new(BTreeSet::new());
    let start = Instant::now();
    check_callback(&zero(joint), &zero(joint), &[seed], |p, q, s| fixture(p, q, joint, s, r)).unwrap();
    let result = evolution_strategy(coach::founder(joint, habits), seed, config, |p, q, s| {
        calls.fetch_add(1, Ordering::Relaxed);
        seeds.lock().unwrap().insert(s);
        fixture(p, q, joint, s, r)
    });
    let wall = start.elapsed().as_secs_f64();
    let calls = calls.into_inner();
    assert_eq!(calls, config.evaluations, "callback calls differ from the budget");
    let es = result.report;
    let threads = rayon::current_num_threads();
    // Fields of the lineage search that this search does not have are zero, so older programs can read the file.
    let plain = Config {
        evaluations: calls,
        lineages: 0,
        protected_rounds: 0,
        review_every: 0,
        extensions: 0,
        children: 0,
        screen_pairs: 0,
        survivors: 0,
        confirm_pairs: 0,
        review_pairs: 0,
        promote_pairs: 0,
        confirm_z: 0.,
        promote_z: 0.,
    };
    let report = Report {
        seed,
        config: plain.clone(),
        spending: Spending { screen: es.training_calls, finish: es.selection_calls, ..Spending::default() },
        reviews: vec![],
        final_challenge: Challenge { lineage: None, gain: es.lead.0, se: es.lead.1, by_opponent: [0.; 4], accepted: true },
        champion_lineage: None,
        lineages: vec![],
    };
    let saved = Saved {
        format: FORMAT.into(),
        version: VERSION,
        mode: mode(joint).into(),
        actions: kinds(joint),
        width: coach::WIDTH,
        seed,
        rules: rule_list.to_vec(),
        habits,
        config: plain,
        budget_evaluations: config.evaluations,
        callback_calls: calls,
        matches: 2 * calls,
        check_calls: 5,
        check_matches: 10,
        threads,
        wall_seconds: wall,
        cpu_seconds_upper_bound: wall * threads as f64,
        fixture_seeds: seeds.into_inner().unwrap(),
        champions: result.champions,
        report,
        es: Some(es),
    };
    store(path, &saved);
    let es = saved.es.as_ref().unwrap();
    println!(
        "{}: {calls} calls, {} matches, {wall:.0} s on {threads} threads, {} generations, {} selection calls, chose {} -> {}",
        saved.mode, saved.matches, es.generations.len(), es.selection_calls, es.finalists[es.chosen].0, path.display()
    );
    let step = es.generations.len().div_ceil(6);
    for part in es.generations.chunks(step) {
        let mean = |f: fn(&sim_core::discovery::Generation) -> f64| part.iter().map(f).sum::<f64>() / part.len() as f64;
        println!(
            "   to call {}: spread {:.0} points by duel, {:.0} by pool, drive {:.2}, centre size {:.2}",
            part.last().unwrap().at, mean(|g| g.spread[0]), mean(|g| g.spread[1]), mean(|g| g.drive), mean(|g| g.size)
        );
    }
    saved
}

/// Signal and noise of one duel between a trial change and its opposite. Trains and selects nothing.
fn probe_run(args: &[String]) {
    assert!(args.len() == 4, "{USAGE}");
    let (p, joint) = if args[0] == "zero" {
        (zero(true), true)
    } else {
        let (mut saved, joint) = load(&args[0]);
        (saved.champions.pop().unwrap(), joint)
    };
    let sigma: f64 = args[1].parse().expect("sigma");
    let [directions, seeds] = [2, 3].map(|i| args[i].parse().expect("count"));
    for linear in [false, true] {
        let start = Instant::now();
        let r = Rules::default();
        let (signal, noise) = probe(&p, 1, sigma, linear, directions, seeds, |p, q, s| fixture(p, q, joint, s, r));
        println!(
            "{} sigma {sigma} {}: true difference {signal:.0} points, noise {noise:.0}, {:.1} calls/s",
            args[0], if linear { "linear" } else { "all" }, (directions * seeds) as f64 / start.elapsed().as_secs_f64()
        );
    }
}

struct Panel {
    margins: Vec<f64>,
    json: Value,
}

/// Colour-balanced matches of a against b on held-out seeds, with diagnostics.
fn panel(a: &Side, b: &Side, base: u32, pairs: u32, r: Rules) -> Panel {
    let rows: Vec<_> = (0..pairs)
        .into_par_iter()
        .map(|i| {
            let start = Instant::now();
            let g = crate::play(a.brain(), b.brain(), base + i, r);
            let h = crate::play(b.brain(), a.brain(), base + i, r);
            let ms = start.elapsed().as_secs_f64() * 500.;
            let (x, y) = (g.score(), h.score());
            let margin = (x[0] - x[1] + y[1] - y[0]) / 2.;
            let steps = [g.coach_steps[0] + h.coach_steps[1], g.coach_steps[1] + h.coach_steps[0]];
            let ([a1, b1], [b2, a2]) = (g.stats, h.stats);
            (margin, [a1, a2], [b1, b2], steps, ms)
        })
        .collect();
    let margins: Vec<f64> = rows.iter().map(|x| x.0).collect();
    let (mean, ci) = mean_ci(&margins);
    let n = 2. * pairs as f64;
    let steps = [0, 1].map(|s| rows.iter().map(|x| x.3[s]).sum::<usize>() as f64 / n);
    let json = json!({
        "seed": base, "pairs": pairs, "matches": 2 * pairs, "mean": mean, "ci95": ci,
        "wins": margins.iter().filter(|m| **m > 0.).count(),
        "losses": margins.iter().filter(|m| **m < 0.).count(),
        "a": average(&rows.iter().flat_map(|x| x.1.clone()).collect::<Vec<_>>()),
        "b": average(&rows.iter().flat_map(|x| x.2.clone()).collect::<Vec<_>>()),
        "coach_steps_per_match": steps,
        // Timed under parallel load; use `speed` for a quiet measure.
        "ms_per_match": rows.iter().map(|x| x.4).sum::<f64>() / pairs as f64,
        "margins": margins,
        "rules": format!("{r:?}"),
    });
    Panel { margins, json }
}

fn print_panel(name: &str, p: &Panel) {
    let v = &p.json;
    let f = |x: &Value| x.as_f64().unwrap();
    println!(
        "{name}: {:+.1} ± {:.1}, wins {} losses {} of {}, decisions/match {:.0} vs {:.0}, {:.1} ms/match",
        f(&v["mean"]), f(&v["ci95"]), v["wins"], v["losses"], v["pairs"],
        f(&v["coach_steps_per_match"][0]), f(&v["coach_steps_per_match"][1]), f(&v["ms_per_match"])
    );
    for side in ["a", "b"] {
        let jobs: Vec<String> = (0..A)
            .filter(|&i| f(&v[side]["start"][i]) > 0.)
            .map(|i| format!("{} {:.1}/{:.1}", NAMES[i], f(&v[side]["done"][i]), f(&v[side]["start"][i])))
            .collect();
        println!("   {side} done/started: {}", jobs.join(", "));
    }
}

/// Refuse seeds used in training and report rule differences.
fn check_held_out(spec: &str, base: u32, pairs: u32, rule_list: &[String]) {
    let Some(rest) = spec.strip_prefix("coach:") else { return };
    let path = split_spec(rest).0;
    let (saved, _) = load(&path);
    let end = base.checked_add(pairs).expect("seed range");
    assert!(saved.fixture_seeds.range(base..end).next().is_none(), "{path}: seeds {base}..{end} were used in training");
    if saved.rules != rule_list {
        eprintln!("note: {path} trained with rules {:?}, evaluating with {:?}", saved.rules, rule_list);
    }
}

fn append(line: &Value) {
    std::fs::create_dir_all("results").unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open("results/coach-eval.jsonl").unwrap();
    writeln!(f, "{line}").unwrap();
}

/// Splits off vs=B from the trailing options.
fn options(args: &[String]) -> (String, Vec<String>) {
    let vs = args.iter().find_map(|a| a.strip_prefix("vs=")).unwrap_or("publicmanual").to_string();
    let rest: Vec<String> = args.iter().filter(|a| !a.starts_with("vs=")).cloned().collect();
    (vs, rule_args(&rest))
}

fn eval(args: &[String]) {
    assert!(args.len() >= 3, "{USAGE}");
    let base: u32 = args[1].parse().expect("seed");
    let pairs: u32 = args[2].parse().expect("pairs");
    assert!(pairs >= 2, "pairs must be at least 2");
    let (vs, rule_list) = options(&args[3..]);
    for spec in [&args[0], &vs] {
        check_held_out(spec, base, pairs, &rule_list);
    }
    let p = panel(&crate::side(&args[0]), &crate::side(&vs), base, pairs, rules(&rule_list));
    print_panel(&format!("{} vs {vs}", args[0]), &p);
    append(&json!({"kind": "eval", "version": VERSION, "a": args[0], "b": vs, "result": p.json}));
}

/// Joint minus independent on identical fixtures against the same opponent.
fn compare(args: &[String]) {
    assert!(args.len() >= 4, "{USAGE}");
    let base: u32 = args[0].parse().expect("seed");
    let pairs: u32 = args[1].parse().expect("pairs");
    assert!(pairs >= 2, "pairs must be at least 2");
    let split = args[2..].iter().position(|a| a.contains('=')).map_or(args.len(), |i| i + 2);
    let files = &args[2..split];
    assert!(!files.is_empty() && files.len() % 2 == 0, "give joint and independent sides in pairs");
    let (vs, rule_list) = options(&args[split..]);
    for spec in files.iter().chain([&vs]) {
        check_held_out(spec, base, pairs, &rule_list);
    }
    // Saved arms must be matched: same training seed, rules and budget.
    for two in files.chunks(2) {
        if let (Some(j), Some(i)) = (two[0].strip_prefix("coach:"), two[1].strip_prefix("coach:")) {
            let ((j, jj), (i, ij)) = (load(&split_spec(j).0), load(&split_spec(i).0));
            assert!(jj && !ij, "order is joint then independent");
            assert!(j.seed == i.seed && j.rules == i.rules && j.habits == i.habits && j.config == i.config, "{two:?} are not matched");
        }
    }
    let opponent = crate::side(&vs);
    let r = rules(&rule_list);
    let mut means = Vec::new();
    for two in files.chunks(2) {
        let [j, i] = [0, 1].map(|k| panel(&crate::side(&two[k]), &opponent, base, pairs, r));
        print_panel(&format!("joint {} vs {vs}", two[0]), &j);
        print_panel(&format!("independent {} vs {vs}", two[1]), &i);
        let d: Vec<f64> = j.margins.iter().zip(&i.margins).map(|(a, b)| a - b).collect();
        let (mean, ci) = mean_ci(&d);
        println!("joint - independent: {mean:+.1} ± {ci:.1} on {pairs} paired seeds");
        means.push(mean);
        append(&json!({"kind": "compare", "version": VERSION, "joint": two[0], "independent": two[1], "vs": vs,
            "difference": mean, "ci95": ci, "a": j.json, "b": i.json}));
    }
    if means.len() > 1 {
        let (mean, ci) = mean_ci(&means);
        // The normal interval is too narrow for a handful of training seeds.
        println!("across {} training seeds: {mean:+.1} ± {ci:.1} (normal approximation), each {means:.1?}", means.len());
    }
}

fn trace(args: &[String]) {
    assert!(args.len() >= 3, "{USAGE}");
    let (a, b) = (crate::side(&args[0]), crate::side(&args[1]));
    let seed: u32 = args[2].parse().expect("seed");
    let r = Rules { record: true, ..rules(&rule_args(&args[3..])) };
    let g = crate::play(a.brain(), b.brain(), seed, r);
    for line in &g.log {
        println!("{line}")
    }
    println!("roster {:?}", roster(seed).map(|i| ROSTER[i].name));
    println!("score {:?} decisions {:?}", g.score(), g.coach_steps);
    println!("{}", serde_json::to_string(&g.stats).unwrap());
}

/// Smallest real run of both arms. Checks determinism, colour balance, exact
/// spending, a saved-file round trip and the matched control. Not a result.
fn smoke(args: &[String]) {
    let dir = PathBuf::from(args.first().map_or("results/coach-smoke", |s| s.as_str()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut config = Config {
        evaluations: 0,
        lineages: 2,
        protected_rounds: 1,
        review_every: 1,
        extensions: 0,
        children: 1,
        screen_pairs: 2,
        survivors: 1,
        confirm_pairs: 2,
        review_pairs: 2,
        promote_pairs: 8,
        confirm_z: 1.,
        promote_z: 1.28,
    };
    config.evaluations = config.minimum_evaluations();
    config.validate().unwrap();
    let r = Rules::default();
    let seed = 7;
    for joint in [true, false] {
        let path = dir.join(format!("{}-s{seed}.json", mode(joint)));
        let saved = train_one(joint, &path, seed, &config, &[], coach::Habits::default());
        let (loaded, was_joint) = load(path.to_str().unwrap());
        assert!(was_joint == joint && loaded.champions == saved.champions, "saved file does not round trip");
        assert_eq!(loaded.matches, 2 * config.evaluations);
        let p = loaded.champions.last().unwrap();
        check_callback(p, &zero(joint), &[11, 12], |p, q, s| fixture(p, q, joint, s, r)).unwrap();
        let g = crate::play(Brain::Coach(p, joint), Brain::PublicManual, 13, r);
        let h = crate::play(Brain::Coach(p, joint), Brain::PublicManual, 13, r);
        let swapped = crate::play(Brain::PublicManual, Brain::Coach(p, joint), 13, r);
        for (i, id) in roster(13).into_iter().enumerate() {
            assert_eq!(g.bots[i].k.name, ROSTER[id].name);
            assert_eq!(swapped.bots[i].k.name, ROSTER[id].name);
        }
        assert!(g.score() == h.score() && g.coach_steps == h.coach_steps, "match does not repeat");
        assert!(!joint || g.coach_steps[0] > 0, "the joint coach was never asked");
        println!("{} decisions per side against publicmanual: {:?}", mode(joint), g.coach_steps);
    }
    for (arm, joint, linear_share) in [("es-full", true, 0.), ("es-linear-first", true, 0.5), ("es-independent", false, 0.)] {
        let config = EsConfig { duels: 4, duel_seeds: 2, pools: 2, pool_seeds: 1, snapshots: 4, ..es_config(joint, 80, linear_share) };
        let path = dir.join(format!("{arm}-s{seed}.json"));
        let saved = es_one(joint, &path, seed, &config, &[], coach::Habits::default());
        let (loaded, was_joint) = load(path.to_str().unwrap());
        assert!(was_joint == joint && loaded.champions == saved.champions && loaded.es.is_some(), "saved file does not round trip");
        assert_eq!(loaded.report.spending.total(), 80);
        check_callback(loaded.champions.last().unwrap(), &zero(joint), &[11], |p, q, s| fixture(p, q, joint, s, r)).unwrap()
    }
    let m = |s: u32| {
        let g = crate::play(Brain::PublicManual, Brain::PublicManual, s, r).score();
        let h = crate::play(Brain::PublicManual, Brain::PublicManual, s, r).score();
        assert_eq!(g, h, "publicmanual does not repeat");
    };
    m(14);
    println!("smoke ok: {} calls per arm", config.evaluations);
}

pub fn run(args: &[String]) {
    match args.first().map(String::as_str) {
        Some("learn") => {
            assert_eq!(args.len(), 3, "{USAGE}");
            train_es(&[
                "independent".into(), args[1].clone(), args[2].clone(),
                "60000".into(), "+hold=1".into(), "+space=1".into(),
            ]);
        }
        Some("train") => train(&args[1..]),
        Some("es") => train_es(&args[1..]),
        Some("probe") => probe_run(&args[1..]),
        Some("eval") => eval(&args[1..]),
        Some("compare") => compare(&args[1..]),
        Some("trace") => trace(&args[1..]),
        Some("smoke") => smoke(&args[1..]),
        _ => eprintln!("{USAGE}"),
    }
}
