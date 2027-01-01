//! Training by evolution strategy and held-out evaluation of the drive coach.
//! One callback call is one colour-swapped fixture: two matches with the rosters of that seed.
use crate::{climb, coach, coach::Habits, control::*, joint, joint::{Nudge, RelayStart}, plan, play::*, report, rules::Rules, world::*};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sim_core::discovery::{EsConfig, EsReport, Policy, evolution_strategy, evolution_strategy_in_field};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    io::Write,
    path::Path,
    sync::{Mutex, atomic::{AtomicUsize, Ordering::Relaxed}},
    time::Instant,
};

#[cfg(test)]
#[path = "coach_cli_tests.rs"]
mod tests;

const FORMAT: &str = "crescendo-coach";
/// Version 1 files hold a coach that decides robot by robot, version 2 files one that decides jointly.
const VERSIONS: [u32; 2] = [1, 2];
/// Side prefix: a version 1 file in the joint layout, untrained there.
const CONVERTED: &str = "joint-from=";
/// The same with the crowding cost moved to the pair rows.
const CONVERTED_PAIR: &str = "joint-from-pair=";
const USAGE: &str = "coach learn joint|independent OUTDIR SEED [EVALUATIONS] [+hold=X] [+space=X] [+relay=X] [+catch=X] [+sigma=X] [+from=FILE.coach.json [+crowd=pair] [+physics=changed] [+pass=X] [+far=X] [+hand=E/L/S/G]] [+train=passing|climb] [+rule=SPEC] [+field=SPEC ... [+field-share=N]]
    (60000, 1 and 1 by default; run again to resume; relay and catch are starting weights of a joint coach only.
    With from they are added to what the file has learned, as are pass, for any pass, and far, for a pass thrown from the far
    half rather than from home (joint::nudged). From 0 to 8 each.
    physics=changed is needed when the source was trained in other physics than the present ones, and refused when it was not.
    from starts at the last champion of a file and takes no habits, as the file has learned its own. A joint coach can
    start from either version, an independent one from version 1.
    train=passing trains the weights about passing only (joint::passing_weights) and keeps all others exactly.
    train=climb does so with the single and the pair row of climbing (joint::climb_weights).
    hand replaces those two rows by hand-written ones before training (climb::hand_set): a taught start, not a discovery.
    crowd=pair moves the learned crowding cost of a joint coach's source to the pair rows (joint::from_independent_crowd).
    rule lays a hand-made rule over a joint coach (rules.rs), for both sides of every training match. It is saved, and the file
    always plays with it. A taught strategy, not a discovery.
    field puts a practice opponent in N of the 4 pool fixtures of every generation, 2 by default. Give it once for each. SPEC is a
    rule (P0/3/20,m feeder, T camper, U camper that follows, g guard), played by a past centre of this run, or side=SIDE.
    The pool is half of the calls and a third of the directions. The final selection meets the field as well.
    A run without field and with the same seed and budget is its control: same fixtures and random changes.
    sigma is the size of a trial change, 0.35 by default; the step per generation shrinks with it)
coach plan OUTDIR SEED CALLS FIRST_SEED FILE.coach.json [+rule=P0/3/20,m] [+start=hand|zero] [+against=coach|SPEC ...] [+physics=changed]
    (freezes the joint coach and trains only when it follows the rule and when it cycles, plan.rs. Every opponent is the same
    coach, alone or under a rule; coach, P0/3/20,m, T and g by default, in equal parts. CALLS is a multiple of 80 times the opponents.
    Run again to resume. The new file holds the coach, the rule with the weights, and the opponents)
coach eval OUT.json FIRST_SEED PAIRS A:B [A:B ...]   (names must not contain ':')
coach report OUT.json FIRST_SEED PAIRS A:B [A:B ...]   (same margins as eval, and what both sides did; see report.rs)
coach nudges OUT.json FIRST_SEED TRIALS FIXTURES PAIRS FILE.coach.json NUDGE [NUDGE ...]   (NUDGE as pass=5,far=2,relay=4,catch=1:
    do random passing-only trial changes of the nudged coach throw passes, and what does the nudge cost against its source?)
coach smoke OUTDIR
sides: FILE.coach.json[@N][!nopairs][!nopass] | habits | joint-habits | joint-zero | joint-relay=RELAY,CATCH | joint-from=FILE.coach.json[@N] | joint-from-pair=FILE.coach.json[@N] (as +crowd=pair) | any other side
physics: TRIAL_FEED, TRIAL_SCATTER, TRIAL_RANGE, TRIAL_AIM, TRIAL_SPEED, TRIAL_MID_SLOW, TRIAL_ALL_AMP, TRIAL_ROLL, TRIAL_BOUNCE, TRIAL_THROW in the environment, saved with every result";

/// The finished coach a run started from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Origin {
    file: String,
    sha256: String,
    /// Which of its champions: always the last.
    champion: usize,
    /// `joint::CROWD_PAIR` if the crowding cost was moved to the pair rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    crowd: Option<String>,
    /// What was added to its weights before training.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nudge: Option<Nudge>,
    /// Arguments of `climb::hand_set` if its climb rows were written by hand before training.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hand: Option<[f64; 4]>,
    /// The physics it was trained in, if they differ from this run's and that was allowed by +physics=changed.
    /// Files that do not record theirs count as normal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    physics_changed_from: Option<Physics>,
    /// Match seeds that file was trained on, its own origin included.
    fixture_seeds: BTreeSet<u32>,
}
#[derive(Serialize, Deserialize)]
struct Saved {
    format: String,
    version: u32,
    actions: usize,
    width: usize,
    seed: u32,
    /// Starting weights, which training could change.
    habits: Habits,
    /// Starting preference for relays, if the run had one. Files without it load as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    relay_start: Option<RelayStart>,
    /// The coach whose weights this run started from. `habits` is zero then: nothing was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<Origin>,
    /// The game it was trained in. Files without it are older and do not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    physics: Option<Physics>,
    /// `joint::ONLY_PASSING` if all other weights were kept as they began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trained: Option<String>,
    /// Hand-made rule the coach was trained inside and plays with. See `rules.rs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rule: Option<String>,
    /// How the weights of its plan choice, in `rule`, were trained (`coach plan`). The coach itself was frozen then: its
    /// weights and `es` are the source's, while calls, seeds and physics are those of the plan training.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    plan: Option<Value>,
    /// SHA-256 of the files of its practice opponents. Their names and share are in `es.config`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    field_files: Option<Value>,
    command: Vec<String>,
    budget_evaluations: usize,
    callback_calls: usize,
    matches: usize,
    /// Calls answered from the journal of an interrupted run. They count in the budget once.
    resumed_calls: usize,
    /// Determinism and colour checks, outside the budget.
    check_calls: usize,
    threads: usize,
    /// Of the finishing process only, when a run was resumed.
    wall_seconds: f64,
    /// Every match seed the search saw, so evaluation can stay held out.
    fixture_seeds: BTreeSet<u32>,
    /// Founder, 12 snapshots, then the submitted policy.
    champions: Vec<Policy>,
    es: EsReport,
}
impl Saved {
    /// Every match seed that shaped these policies, the source's included.
    fn seen(&self) -> BTreeSet<u32> {
        self.fixture_seeds.iter().chain(self.from.iter().flat_map(|o| &o.fixture_seeds)).copied().collect()
    }
}
/// Where the weights of a new run begin.
#[derive(Clone)]
enum Start {
    Fresh(Habits, Option<RelayStart>),
    /// True for a joint policy.
    From(Policy, bool, Origin),
}
pub(crate) fn physics_name(p: &Physics) -> String {
    let (Value::Object(now), Value::Object(usual)) = (json!(p), json!(Physics::NORMAL)) else { unreachable!() };
    // Options that are off are left out of the normal ones.
    let other: Vec<String> = now.iter().filter(|(k, v)| usual.get(*k) != Some(*v)).map(|(k, v)| format!("{k}={v}")).collect();
    if other.is_empty() { "normal".into() } else { other.join(" ") }
}
fn origin(path: &str, crowd: bool) -> Start {
    origin_with(path, crowd, false, None, None)
}
/// The source's physics if they differ from the present ones. The difference and the permission must go together, so an
/// option that was forgotten or misspelt stops the run either way.
fn changed_physics(path: &str, source: Option<Physics>, now: Physics, allowed: bool) -> Option<Physics> {
    let old = source.unwrap_or(Physics::NORMAL);
    let told = if source.is_some() { "" } else { " (not recorded, taken as normal)" };
    let (a, b) = (physics_name(&old), physics_name(&now));
    assert!(old == now || allowed, "{path} was trained in physics {a}{told}, this run has {b}. Set the TRIAL_ options alike, or give +physics=changed");
    assert!(old != now || !allowed, "+physics=changed, but {path} was trained in the same physics, {a}{told}. Is a TRIAL_ option missing?");
    (old != now).then_some(old)
}
fn origin_with(path: &str, crowd: bool, changed: bool, nudge: Option<Nudge>, hand: Option<[f64; 4]>) -> Start {
    let s = load(path);
    let physics_changed_from = changed_physics(path, s.physics, *physics(), changed);
    let joint = s.version == VERSIONS[1];
    assert!(!(joint && crowd), "{path}: +crowd=pair takes an independent coach (version 1)");
    let champion = s.champions.len() - 1;
    let o = Origin { file: path.into(), sha256: sha256(&fs::read(path).unwrap()), champion, crowd: crowd.then(|| joint::CROWD_PAIR.into()), nudge, hand, physics_changed_from, fixture_seeds: s.seen() };
    Start::From(s.champions[champion].clone(), joint, o)
}
/// FIPS 180-4, so that `Get-FileHash` can confirm a source file.
pub(crate) fn sha256(data: &[u8]) -> String {
    let primes = || (2u32..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0));
    // First 32 bits of the fraction of a root, from integers: the floor of root(n) * 2^32.
    let root = |n: u32, power: u32| {
        let (mut lo, mut hi) = (0u128, 1u128 << 37);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            // Cubes of 37-bit numbers fit in 128 bits.
            if mid.pow(power) <= (n as u128) << (32 * power) { lo = mid } else { hi = mid }
        }
        lo as u32
    };
    let k: Vec<u32> = primes().take(64).map(|n| root(n, 3)).collect();
    let mut h: Vec<u32> = primes().take(8).map(|n| root(n, 2)).collect();
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 { m.push(0) }
    m.extend((data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks_exact(64) {
        let mut w: Vec<u32> = block.chunks_exact(4).map(|b| u32::from_be_bytes(b.try_into().unwrap())).collect();
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ w[i - 15] >> 3;
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ w[i - 2] >> 10;
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1))
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let t1 = v[7].wrapping_add(s1).wrapping_add(v[4] & v[5] ^ !v[4] & v[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add(v[0] & v[1] ^ v[0] & v[2] ^ v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(t2)
        }
        h.iter_mut().zip(v).for_each(|(h, v)| *h = h.wrapping_add(v))
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
fn shape(joint: bool) -> (usize, usize) {
    if joint { (joint::ROWS, joint::JOINT_WIDTH) } else { (ACTIONS, coach::WIDTH) }
}
fn control(joint: bool, p: &Policy) -> Control {
    if joint { Control::Joint(p.clone()) } else { Control::Coach(p.clone()) }
}
fn founder(joint: bool, h: Habits) -> Policy {
    if joint { joint::founder(h) } else { coach::founder(h) }
}
fn start(joint: bool, s: &Start) -> Policy {
    match s {
        Start::Fresh(h, Some(s)) => {
            assert!(joint, "only a joint coach can start with a relay preference");
            joint::relay_founder(*h, *s)
        }
        Start::Fresh(h, None) => founder(joint, *h),
        Start::From(p, from_joint, o) => {
            let p = match (joint, from_joint, &o.crowd) {
                (false, true, _) => panic!("an independent coach cannot start from a joint one"),
                (true, true, _) | (false, false, None) => p.clone(),
                (true, false, None) => joint::from_independent(p),
                (true, false, Some(_)) => joint::from_independent_crowd(p),
                (false, false, Some(_)) => panic!("+crowd=pair is for a joint coach only"),
            };
            assert!(joint || o.nudge.is_none() && o.hand.is_none(), "a nudge or hand-set rows are for a joint coach only");
            let p = o.hand.map_or(p.clone(), |[e, l, s, g]| climb::hand_set(&p, e, l, s, g));
            o.nudge.as_ref().map_or(p.clone(), |n| joint::nudged(&p, n))
        }
    }
}
fn load(path: &str) -> Saved {
    let s: Saved = serde_json::from_slice(&fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(s.format == FORMAT && VERSIONS.contains(&s.version), "{path}: not a {FORMAT} file of version 1 or 2");
    let (rows, width) = shape(s.version == VERSIONS[1]);
    assert!((s.actions, s.width) == (rows, width) && s.champions.iter().all(|p| p.validate(rows, width)) && !s.champions.is_empty(), "{path}: layout differs");
    s
}
fn file(name: &str) -> Option<&str> {
    let name = name.strip_prefix(CONVERTED).or(name.strip_prefix(CONVERTED_PAIR)).unwrap_or(name);
    let name = if name.starts_with("hand=") || ["climber=", "rule=", "added="].iter().any(|p| name.starts_with(p)) { name.rsplit('=').next().unwrap() } else { name };
    let path = name.split('@').next().unwrap();
    path.ends_with(".coach.json").then_some(path)
}
/// Coach sides. None for the older side names.
pub fn side(name: &str) -> Option<Control> {
    match name {
        "habits" => return Some(control(false, &founder(false, Habits { hold: 1., space: 1. }))),
        "joint-habits" => return Some(control(true, &founder(true, Habits { hold: 1., space: 1. }))),
        "joint-zero" => return Some(control(true, &founder(true, Habits::default()))),
        _ => {}
    }
    if let Some(v) = name.strip_prefix("joint-relay=") {
        let (r, c) = v.split_once(',').expect("joint-relay=RELAY,CATCH");
        let s = RelayStart { version: joint::RELAY_START, relay: r.parse().expect("number"), catch: c.parse().expect("number") };
        return Some(control(true, &joint::relay_founder(Habits { hold: 1., space: 1. }, s)));
    }
    let s = load(file(name)?);
    let n = name.split_once('@').map_or(s.champions.len() - 1, |(_, n)| n.parse().expect("champion index"));
    if name.starts_with(CONVERTED_PAIR) {
        assert_eq!(s.version, VERSIONS[0], "{name}: takes an independent coach (version 1)");
        return Some(control(true, &joint::from_independent_crowd(&s.champions[n])));
    }
    if name.starts_with(CONVERTED) {
        assert_eq!(s.version, VERSIONS[0], "{name}: takes an independent coach (version 1)");
        return Some(control(true, &joint::from_independent(&s.champions[n])));
    }
    Some(ruled(s.version == VERSIONS[1], &s.champions[n], s.rule.as_deref().map(Rules::parse).as_ref()))
}
fn ruled(joint: bool, p: &Policy, rule: Option<&Rules>) -> Control {
    match rule {
        Some(r) => { assert!(joint, "+rule is for a joint coach only"); Control::Ruled(p.clone(), r.clone()) }
        None => control(joint, p),
    }
}
fn fixture(joint: bool, p: &Policy, q: &Policy, s: u32, rule: Option<&Rules>) -> f64 {
    pair(&ruled(joint, p, rule), &ruled(joint, q, rule), s)
}
/// A practice opponent of a run.
enum Foe {
    /// A past centre of the run under this rule.
    Plan(Rules),
    Side(Control),
}
/// The field, and the hash of every file it reads.
fn field(specs: &[String], load_side: &dyn Fn(&str) -> Control) -> (Vec<Foe>, Value) {
    let mut files = json!({});
    let foes = specs.iter().map(|s| match s.strip_prefix("side=") {
        Some(name) => {
            if let Some(f) = file(name.split('!').next().unwrap()) { files[f] = json!(sha256(&fs::read(f).unwrap_or_else(|e| panic!("{f}: {e}")))) }
            Foe::Side(load_side(name))
        }
        None => Foe::Plan(Rules::parse(s)),
    }).collect();
    (foes, files)
}
fn check(joint: bool, p: &Policy, q: &Policy, s: u32, rule: Option<&Rules>) {
    let m = fixture(joint, p, q, s, rule);
    assert_eq!(m, fixture(joint, p, q, s, rule), "not deterministic");
    assert_eq!(m, -fixture(joint, q, p, s, rule), "not colour balanced");
    assert_eq!(fixture(joint, p, p, s, rule), 0., "not colour balanced")
}
/// Results already played, by policies and seed. The search is deterministic, so a restarted run asks the same
/// questions and passes over the played part at once.
fn key(p: &Policy, q: &Policy, s: u32, weights: &impl Fn(&Policy, &mut dyn FnMut(u64))) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ s as u64;
    for p in [p, q] {
        weights(p, &mut |w| {
            h = (h ^ w).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            h ^= h >> 29
        })
    }
    h
}
/// Every match of a run, so that a stopped one can go on. It belongs to one configuration, `about`.
struct Journal {
    known: HashMap<u64, f64>,
    log: Mutex<fs::File>,
    resumed: AtomicUsize,
}
impl Journal {
    fn open(dir: &Path, seed: u32, about: &Value) -> Self {
        let about = serde_json::to_string_pretty(about).unwrap();
        let (note, log) = (dir.join(format!("s{seed}.journal.json")), dir.join(format!("s{seed}.journal")));
        if note.exists() {
            assert_eq!(fs::read_to_string(&note).unwrap(), about, "{} is from another setup or other physics", note.display())
        } else {
            fs::write(&note, &about).unwrap()
        }
        let mut old = fs::read(&log).unwrap_or_default();
        old.truncate(old.len() / 16 * 16);
        let known = old.chunks_exact(16)
            .map(|r| (u64::from_le_bytes(r[..8].try_into().unwrap()), f64::from_le_bytes(r[8..].try_into().unwrap())))
            .collect();
        fs::write(&log, &old).unwrap();
        Journal { known, log: Mutex::new(fs::OpenOptions::new().append(true).open(&log).unwrap()), resumed: AtomicUsize::new(0) }
    }
    fn ask(&self, k: u64, play: impl Fn() -> f64) -> f64 {
        if let Some(&m) = self.known.get(&k) {
            // A sample is played again, so a changed game cannot continue an old run.
            if self.resumed.fetch_add(1, Relaxed) < 24 {
                assert_eq!(m, play(), "the journal does not match this build")
            }
            return m;
        }
        let m = play();
        self.log.lock().unwrap().write_all(&[k.to_le_bytes(), m.to_le_bytes()].concat()).unwrap();
        m
    }
}

/// Generations of a plan training. A larger budget tries more directions in each.
const PLAN_GENERATIONS: usize = 40;
/// Size of a trial change of each plan weight: larger for the inputs that stay small.
const PLAN_TRIAL: [f64; plan::INPUTS] = [0.5, 0.5, 0.5, 0.5, 1.5, 1.5, 1.5, 0.5];
/// Move per generation, in trial sizes, when the results are pure noise.
const PLAN_STEP: f64 = 0.25;
/// `coach plan`: see USAGE. The coach is frozen. Only the weights of the plan choice move, by the official margin against
/// an equal mix of opponents, all with the same frozen coach. The result is the mean of the last half of the run.
fn learn_plan(args: &[String], generations: usize) -> Saved {
    let (more, rest): (Vec<&String>, Vec<&String>) = args.iter().partition(|a| a.starts_with('+'));
    let [dir, seed, calls, first, file] = rest[..] else { panic!("{USAGE}") };
    let [seed, calls, first] = [seed, calls, first].map(|x| x.parse::<u32>().expect("number"));
    let (mut rule, mut start, mut against, mut changed) = ("P0/3/20,m", plan::HAND, vec![], false);
    for a in more {
        match a[1..].split_once('=').expect("+name=value") {
            ("rule", v) => rule = v,
            ("start", "hand") => {}
            ("start", "zero") => start = [0.; plan::INPUTS],
            ("against", v) => against.push(v),
            ("physics", "changed") => changed = true,
            _ => panic!("{USAGE}"),
        }
    }
    if against.is_empty() { against = vec!["coach", "P0/3/20,m", "T", "g"] }
    let base = Rules::parse(rule);
    assert!(base.score.is_none(), "+rule is the plan without h or L");
    let source = load(file);
    assert!(source.version == VERSIONS[1] && source.rule.is_none(), "{file}: a joint coach without a rule of its own");
    let Start::From(coach, _, from) = origin_with(file, false, changed, None, None) else { unreachable!() };
    let foes: Vec<Control> = against.iter().map(|s| if *s == "coach" { control(true, &coach) } else { Control::Ruled(coach.clone(), Rules::parse(s)) }).collect();
    let each = 2 * generations * foes.len();
    let directions = calls as usize / each;
    assert!(directions >= 2 && directions * each == calls as usize, "calls must be a multiple of {each}, at least {}", 2 * each);
    let seeds = first..first.checked_add((directions * generations) as u32).unwrap();
    assert!(seeds.end <= 900_000 || seeds.start >= 1_000_000, "seeds 900000 to 999999 are kept for evaluation");
    let (dir, clock) = (Path::new(dir), Instant::now());
    fs::create_dir_all(dir).unwrap();
    let path = dir.join(format!("s{seed}.coach.json"));
    assert!(!path.exists(), "{} exists", path.display());
    println!("physics: {}", physics_name(physics()));
    let mut about = json!({"mode": "plan-1", "seed": seed, "calls": calls, "first_seed": first, "rule": rule, "start": start, "opponents": against,
        "generations": generations, "directions": directions, "trial": PLAN_TRIAL, "step": PLAN_STEP, "inputs": plan::INPUT,
        "from": {"file": from.file, "sha256": from.sha256, "champion": from.champion}, "physics": physics()});
    let journal = Journal::open(dir, seed, &about);
    let side = |w: &[f64; plan::INPUTS]| {
        let mut r = base.clone();
        r.score = Some(*w);
        Control::Ruled(coach.clone(), r)
    };
    let mut r = sim_core::Random(seed.wrapping_mul(7919).wrapping_add(1));
    let mut normal = || (0..12).map(|_| r.draw()).sum::<f64>() - 6.;
    let (mut w, mut sum, mut history) = (start, [0.; plan::INPUTS], vec![]);
    for g in 0..generations {
        let ways: Vec<[f64; plan::INPUTS]> = (0..directions).map(|_| std::array::from_fn(|_| normal())).collect();
        let tried: Vec<([f64; plan::INPUTS], Control)> = ways.iter().flat_map(|d| [1., -1.].map(|s| std::array::from_fn(|i| w[i] + s * PLAN_TRIAL[i] * d[i])))
            .map(|v| (v, side(&v))).collect();
        // Both ends of a direction meet every opponent on one fixture of their own.
        let m: Vec<f64> = (0..tried.len() * foes.len()).into_par_iter().with_max_len(1).map(|t| {
            let (n, foe) = (t / foes.len(), t % foes.len());
            let s = first + (g * directions + n / 2) as u32;
            let k = tried[n].0.iter().map(|x| x.to_bits()).chain([foe as u64]).fold(0xcbf2_9ce4_8422_2325u64 ^ s as u64, |h, x| { let h = (h ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15); h ^ h >> 29 });
            journal.ask(k, || pair(&tried[n].1, &foes[foe], s))
        }).collect();
        let total: Vec<f64> = m.chunks_exact(foes.len()).map(|x| x.iter().sum()).collect();
        let gain: Vec<f64> = total.chunks_exact(2).map(|x| x[0] - x[1]).collect();
        let size = (gain.iter().map(|x| x * x).sum::<f64>() / directions as f64).sqrt().max(1e-9);
        let by: Vec<f64> = (0..foes.len()).map(|f| m.iter().skip(f).step_by(foes.len()).sum::<f64>() / tried.len() as f64).collect();
        history.push(json!({"weights": w, "margin_by_opponent": by}));
        for i in 0..plan::INPUTS {
            w[i] += PLAN_STEP * PLAN_TRIAL[i] * ways.iter().zip(&gain).map(|(d, g)| d[i] * g / size).sum::<f64>() / (directions as f64).sqrt();
            if g >= generations / 2 { sum[i] += w[i] / (generations - generations / 2) as f64 }
        }
        if (g + 1) % 10 == 0 { println!("generation {}: {} against {}", g + 1, by.iter().map(|x| format!("{x:+.1}")).collect::<Vec<_>>().join(" "), against.join(" | ")) }
    }
    about["weights"] = json!(sum);
    about["history"] = json!(history);
    let rule = format!("{rule},L{}", sum.map(|x| x.to_string()).join("/"));
    println!("{}: {calls} calls, {:.1} s\n{rule}", path.display(), clock.elapsed().as_secs_f64());
    let saved = Saved {
        seed, from: Some(from), physics: Some(*physics()), trained: None, rule: Some(rule), plan: Some(about), field_files: None, habits: Habits::default(), relay_start: None,
        command: std::env::args().collect(), budget_evaluations: calls as usize, callback_calls: calls as usize, matches: 2 * calls as usize,
        resumed_calls: journal.resumed.into_inner(), check_calls: 0, threads: rayon::current_num_threads(), wall_seconds: clock.elapsed().as_secs_f64(),
        fixture_seeds: seeds.collect(), champions: vec![coach], ..source
    };
    let part = path.with_extension("part");
    fs::write(&part, serde_json::to_vec(&saved).unwrap()).unwrap();
    fs::rename(&part, &path).unwrap();
    saved
}
fn learn(args: &[String], load_side: &dyn Fn(&str) -> Control) -> Saved {
    let (first, rest): (Vec<&String>, Vec<&String>) = args.iter().partition(|a| a.starts_with('+'));
    assert!((3..=4).contains(&rest.len()), "{USAGE}");
    let joint = match rest[0].as_str() {
        "joint" => true,
        "independent" => false,
        _ => panic!("{USAGE}"),
    };
    let mut habits = Habits { hold: 1., space: 1. };
    let (mut relay, mut catch) = (0., 0.);
    let (mut from, mut sigma, mut named, mut rule) = (None::<&str>, None, false, None::<&str>);
    let (mut crowd, mut only, mut changed, mut hand) = (false, None, false, None);
    let (mut pass, mut far) = (0., 0.);
    let (mut foes, mut share) = (vec![], None);
    for a in first {
        let (k, v) = a[1..].split_once('=').expect("+hold=X, +space=X, +relay=X, +catch=X, +sigma=X or +from=FILE");
        if k == "from" {
            assert!(from.replace(v).is_none(), "one +from only");
            continue;
        }
        if k == "crowd" {
            assert_eq!(v, "pair", "+crowd=pair is the only choice");
            crowd = true;
            continue;
        }
        if k == "train" {
            only = Some(match v { "passing" => joint::ONLY_PASSING, "climb" => joint::ONLY_CLIMB, _ => panic!("+train=passing or +train=climb") });
            continue;
        }
        if k == "rule" {
            Rules::parse(v);
            rule = Some(v);
            continue;
        }
        if k == "field" {
            foes.push(v.to_string());
            continue;
        }
        if k == "field-share" {
            share = Some(v.parse().expect("number of fixtures"));
            continue;
        }
        if k == "hand" {
            let n: Vec<f64> = v.split('/').map(|x| x.parse().expect("number")).collect();
            let n: [f64; 4] = n.try_into().expect("+hand=EMPTY/LOADED/SHARE/GAIN");
            assert!(n[..2].iter().all(|x| (0. ..=15.).contains(x)) && (0. ..=7.).contains(&n[2]) && (1. ..=8.).contains(&n[3]), "+hand: times 0 to 15 s, share 0 to 7, gain 1 to 8");
            hand = Some(n);
            continue;
        }
        if k == "physics" {
            assert_eq!(v, "changed", "+physics=changed is the only choice");
            changed = true;
            continue;
        }
        let v: f64 = v.parse().expect("number");
        if k == "sigma" {
            sigma = Some(v);
            continue;
        }
        assert!((0. ..=8.).contains(&v), "habits run from 0 to 8");
        named |= matches!(k, "hold" | "space");
        match k {
            "hold" => habits.hold = v,
            "space" => habits.space = v,
            "pass" => pass = v,
            "far" => far = v,
            "relay" => relay = v,
            "catch" => catch = v,
            _ => panic!("unknown habit {k}"),
        }
    }
    let seed: u32 = rest[2].parse().expect("seed");
    if let Some(f) = from {
        let old = load(f).rule;
        assert!(old.is_none() || old.as_deref() == rule, "{f} was trained inside the rule {old:?}. Give the same +rule");
    }
    let mut config = EsConfig::for_budget(rest.get(3).map_or(60_000, |n| n.parse().expect("evaluations")), 0.);
    let nudge = (from.is_some() && [relay, catch, pass, far].iter().any(|x| *x > 0.)).then_some(Nudge { version: joint::NUDGE, relay, catch, pass, far });
    assert!(from.is_some() || pass == 0. && far == 0. && !changed && hand.is_none(), "+pass, +far, +hand and +physics=changed need +from");
    let relay = (from.is_none() && (relay > 0. || catch > 0.)).then_some(RelayStart { version: joint::RELAY_START, relay, catch });
    if let Some(s) = sigma { config.sigma = s }
    assert!(share.is_none() || !foes.is_empty(), "+field-share needs +field");
    if !foes.is_empty() { config = config.with_field(foes, share.unwrap_or(2)) }
    // The source has learned its own habits. Adding ours would count them twice.
    assert!(from.is_none() || !named, "+from cannot be combined with +hold or +space");
    assert!(!crowd || from.is_some() && joint, "+crowd=pair needs a joint coach and +from");
    train_with(joint, Path::new(rest[1]), seed, from.map_or(Start::Fresh(habits, relay), |f| origin_with(f, crowd, changed, nudge, hand)), only, rule, config, load_side)
}
fn train(joint: bool, dir: &Path, seed: u32, begin: Start, only: Option<&str>, rule: Option<&str>, config: EsConfig) -> Saved {
    train_with(joint, dir, seed, begin, only, rule, config, &|name| side(name).unwrap_or_else(|| panic!("{name}: not a coach side")))
}
/// `load_side` reads the fixed sides of the field.
#[allow(clippy::too_many_arguments)]
fn train_with(joint: bool, dir: &Path, seed: u32, begin: Start, only: Option<&str>, rule: Option<&str>, config: EsConfig, load_side: &dyn Fn(&str) -> Control) -> Saved {
    config.validate().unwrap();
    let (foes, field_files) = field(&config.field, load_side);
    assert!(joint || !foes.iter().any(|f| matches!(f, Foe::Plan(_))), "a rule in the field is for a joint coach only");
    fs::create_dir_all(dir).unwrap();
    let path = dir.join(format!("s{seed}.coach.json"));
    assert!(!path.exists(), "{} exists", path.display());
    let clock = Instant::now();
    println!("physics: {}", physics_name(physics()));
    let first = start(joint, &begin);
    let (habits, relay, from) = match begin {
        Start::Fresh(h, r) => (h, r, None),
        Start::From(_, _, o) => (Habits::default(), None, Some(o)),
    };
    let rules = rule.map(Rules::parse);
    let rules = rules.as_ref();
    check(joint, &first, &founder(joint, Habits::default()), seed, rules);

    // The journal belongs to one configuration.
    let (rows, width) = shape(joint);
    let mut about = json!({"seed": seed, "habits": habits, "config": config, "width": width});
    if joint { about["mode"] = "joint".into() }
    if let Some(s) = relay { about["relay_start"] = json!(s) }
    if let Some(o) = &from { about["from"] = json!({"file": o.file, "sha256": o.sha256, "champion": o.champion});
        if let Some(c) = &o.crowd { about["from"]["crowd"] = json!(c) }
        if let Some(n) = &o.nudge { about["from"]["nudge"] = json!(n); println!("nudge: {}", json!(n)) }
        if let Some(h) = &o.hand { about["from"]["hand"] = json!(h); println!("climb rows written by hand: {}", json!(h)) }
        if let Some(p) = &o.physics_changed_from { about["from"]["physics_changed_from"] = json!(p); println!("the source was trained in physics {}", physics_name(p)) }
    }
    // Fixed weights are put back before every match, so their trial changes never act. The search itself is untouched.
    assert!(joint || only.is_none(), "+train is for a joint coach only");
    let trained = only.map(str::to_string);
    if let Some(t) = &trained { about["train"] = json!(t) }
    if let Some(r) = rule { about["rule"] = json!(r); println!("rule laid over both sides: {r}") }
    // The names and the share are in `config`.
    if !foes.is_empty() {
        about["field_files"] = field_files.clone();
        println!("practice opponents in {} of {} pool fixtures: {}", config.field_seeds, config.pool_seeds, config.field.join(" | "))
    }
    let base = first.clone();
    let free = only.map_or(vec![], joint::free_weights);
    let real = |p: &Policy| if only.is_some() { joint::hold_fixed(p, &base, &free) } else { p.clone() };
    // Left out when normal, so that earlier journals can still be continued.
    if *physics() != Physics::NORMAL { about["physics"] = json!(physics()) }
    let journal = Journal::open(dir, seed, &about);

    let calls = AtomicUsize::new(0);
    let seeds = Mutex::new(BTreeSet::new());
    let words = |p: &Policy, f: &mut dyn FnMut(u64)| p.weights().iter().for_each(|w| f(w.to_bits()));
    let mut result = evolution_strategy_in_field(first, seed, &config, |p, q, foe, s| {
        let n = calls.fetch_add(1, Relaxed) + 1;
        seeds.lock().unwrap().insert(s);
        if n % 6000 == 0 {
            eprintln!("{n}/{} calls, {:.0} s", config.evaluations, clock.elapsed().as_secs_f64())
        }
        let (p, q) = (&real(p), &real(q));
        // No seed is both with and without the field, so the key need not say.
        journal.ask(key(p, q, s, &words), || match foe.map(|k| &foes[k]) {
            None => fixture(joint, p, q, s, rules),
            Some(Foe::Plan(r)) => pair(&ruled(joint, p, rules), &ruled(joint, q, Some(r)), s),
            Some(Foe::Side(c)) => pair(&ruled(joint, p, rules), c, s),
        })
    });
    // The search does not know that some weights were kept, so it counts them all.
    if only.is_some() { result.report.weights = [free.iter().filter(|f| **f).count(); 2] }
    let calls = calls.into_inner();
    assert_eq!(calls, config.evaluations, "callback calls differ from the budget");
    let saved = Saved {
        format: FORMAT.into(),
        version: VERSIONS[joint as usize],
        actions: rows,
        width,
        seed,
        habits,
        relay_start: relay,
        from,
        physics: Some(*physics()),
        trained,
        rule: rule.map(str::to_string),
        plan: None,
        field_files: (!foes.is_empty()).then_some(field_files),
        command: std::env::args().collect(),
        budget_evaluations: config.evaluations,
        callback_calls: calls,
        matches: 2 * calls,
        resumed_calls: journal.resumed.into_inner(),
        check_calls: 4,
        threads: rayon::current_num_threads(),
        wall_seconds: clock.elapsed().as_secs_f64(),
        fixture_seeds: seeds.into_inner().unwrap(),
        champions: result.champions.iter().map(&real).collect(),
        es: result.report,
    };
    // A stopped run leaves no half-written result behind.
    let part = path.with_extension("part");
    fs::write(&part, serde_json::to_vec(&saved).unwrap()).unwrap();
    fs::rename(&part, &path).unwrap();
    let es = &saved.es;
    println!("{}: {calls} calls ({} resumed), {} matches, {:.1} s on {} threads, {} generations, {} selection calls, {} fixture seeds, chose {}",
        path.display(), saved.resumed_calls, saved.matches, saved.wall_seconds, saved.threads, es.generations.len(), es.selection_calls,
        saved.fixture_seeds.len(), es.finalists[es.chosen].0);
    if only.is_some() { println!("   {} of {} weights trained; drive and size below also count the idle walk of the others", es.weights[1], base.weights().len()) }
    for (name, m) in &es.finalists {
        println!("   {name}: {m:+.2} against the other finalists")
    }
    for line in es.field_lines() { println!("   {line}") }
    for part in es.generations.chunks(es.generations.len().div_ceil(6)) {
        let mean = |f: fn(&sim_core::discovery::Generation) -> f64| part.iter().map(f).sum::<f64>() / part.len() as f64;
        println!("   to call {}: spread {:.1} by duel, {:.1} by pool, drive {:.2}, size {:.2}",
            part.last().unwrap().at, mean(|g| g.spread[0]), mean(|g| g.spread[1]), mean(|g| g.drive), mean(|g| g.size));
    }
    saved
}
/// Refuses fixtures that a coach of this match-up was trained on. Returns what was checked.
fn held_out(a: &str, b: &str, first: u32, pairs: u32, told: &mut BTreeSet<String>) -> Vec<Value> {
    let mut checked = vec![];
    for f in [a, b].into_iter().filter_map(|n| file(n.split('!').next().unwrap())) {
        let s = load(f);
        let trained = s.physics.as_ref().map_or("not recorded".into(), physics_name);
        if s.physics.is_some_and(|p| p != *physics()) && told.insert(f.to_string()) {
            println!("note: {f} was trained with other physics: {trained}")
        }
        let seen = s.seen();
        let used = seen.range(first..first + pairs).count();
        assert_eq!(used, 0, "{f}: held-out seeds were used in training");
        checked.push(json!({"file": f, "training_seeds": seen.len(), "shared_with_panel": used, "trained_with_physics": trained}))
    }
    checked
}
/// Mean, half width of the 95% interval and fixtures won.
fn summary(margins: &[f64]) -> (f64, f64, usize) {
    let n = margins.len() as f64;
    let mean = margins.iter().sum::<f64>() / n;
    let ci = 1.96 * (margins.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.) / n).sqrt();
    (mean, ci, margins.iter().filter(|m| **m > 0.).count())
}
/// Held-out panel. Every match-up uses the same seeds, so rows can be compared pair by pair.
fn eval(args: &[String], load_side: &dyn Fn(&str) -> Control) {
    assert!(args.len() >= 4, "{USAGE}");
    let out = &args[0];
    assert!(!Path::new(out).exists(), "refusing to overwrite {out}");
    let (first, pairs): (u32, u32) = (args[1].parse().expect("seed"), args[2].parse().expect("pairs"));
    let clock = Instant::now();
    let mut rows = vec![];
    println!("physics: {}", physics_name(physics()));
    let mut told = BTreeSet::new();
    for name in &args[3..] {
        let (a, b) = name.split_once(':').expect("A:B");
        let checked = held_out(a, b, first, pairs, &mut told);
        let (x, y) = (load_side(a), load_side(b));
        let m: Vec<(f64, [f64; 2])> = (0..pairs).into_par_iter().map(|k| {
            let (g, h) = (game(&x, &y, first + k, false).score(), game(&y, &x, first + k, false).score());
            ((g[0] - g[1] + h[1] - h[0]) / 2., [(g[0] + h[1]) / 2., (g[1] + h[0]) / 2.])
        }).collect();
        let n = pairs as f64;
        let margins: Vec<f64> = m.iter().map(|r| r.0).collect();
        let (mean, ci, won) = summary(&margins);
        let score = [0, 1].map(|s| m.iter().map(|r| r.1[s]).sum::<f64>() / n);
        println!("{a} v {b}: {mean:+.2} +- {ci:.2}, won {won}/{pairs}, scores {:.1} {:.1}", score[0], score[1]);
        rows.push(json!({"a": a, "b": b, "mean": mean, "ci95": ci, "won": won,
            "lost": margins.iter().filter(|m| **m < 0.).count(), "mean_score": score, "margins": margins, "disjoint": checked}));
    }
    let v: Value = json!({"first_seed": first, "pairs": pairs, "matches_per_row": 2 * pairs, "command": std::env::args().collect::<Vec<_>>(),
        "physics": physics(), "threads": rayon::current_num_threads(), "seconds": clock.elapsed().as_secs_f64(), "rows": rows});
    fs::write(out, serde_json::to_string_pretty(&v).unwrap()).unwrap()
}
/// The file behind a side, with its hash. None for hand-written and made-up sides.
fn source_file(name: &str) -> Value {
    let plain = name.split('!').next().unwrap();
    if let Some(f) = file(plain) {
        let s = load(f);
        let champion = plain.split_once('@').map_or(s.champions.len() - 1, |(_, n)| n.parse().expect("champion index"));
        return json!({"file": f, "sha256": sha256(&fs::read(f).unwrap()), "version": s.version, "champion": champion, "training_seed": s.seed,
            "trained": s.trained, "from": s.from.as_ref().map(|o| json!({"file": o.file, "sha256": o.sha256, "champion": o.champion}))})
    }
    let f = plain.split('@').next().unwrap();
    fs::read(f).map_or(Value::Null, |data| json!({"file": f, "sha256": sha256(&data)}))
}
/// The panel of `eval` with what both sides did in it.
fn report(args: &[String], load_side: &dyn Fn(&str) -> Control) {
    assert!(args.len() >= 4, "{USAGE}");
    let out = &args[0];
    assert!(!Path::new(out).exists(), "refusing to overwrite {out}");
    let (first, pairs): (u32, u32) = (args[1].parse().expect("seed"), args[2].parse().expect("pairs"));
    let clock = Instant::now();
    println!("physics: {}", physics_name(physics()));
    let mut told = BTreeSet::new();
    let rows: Vec<Value> = args[3..].iter().map(|name| {
        let (a, b) = name.split_once(':').expect("A:B");
        let checked = held_out(a, b, first, pairs, &mut told);
        let panel = report::play_panel(&load_side(a), &load_side(b), first, pairs);
        let margins: Vec<f64> = panel.iter().map(report::margin).collect();
        let (mean, ci, won) = summary(&margins);
        println!("{a} v {b}: {mean:+.2} +- {ci:.2}, won {won}/{pairs}");
        let sides = [0, 1].map(|who| report::measures(&panel, who));
        for (name, s) in [a, b].iter().zip(&sides) {
            let x = |path: &str| s.pointer(path).and_then(Value::as_f64).expect("a measure");
            println!("   {name}: score {:.1}, amp notes {:.2} (slots {}), amplified {:.2}, passes ordered {:.2} thrown {:.2}, relays {:.2}, stolen {:.2}, climbs {:.2} of {:.2}",
                x("/score"), x("/amp/scored"), [0, 1, 2].map(|k| format!("{:.2}", x(&format!("/amp/scored_by_slot/{k}")))).join(" "),
                x("/amplified_speaker_notes"), x("/passes/ordered"), x("/passes/thrown"), x("/passes/completed_relays"), x("/passes/stolen"),
                x("/stage/climb_succeeded"), x("/stage/climb_tried"))
        }
        let [p, q] = sides;
        json!({"a": a, "b": b, "mean": mean, "ci95": ci, "won": won, "lost": margins.iter().filter(|m| **m < 0.).count(),
            "margins": margins, "files": [source_file(a), source_file(b)], "disjoint": checked, "side_a": p, "side_b": q})
    }).collect();
    let program = fs::read(std::env::current_exe().unwrap()).map(|d| sha256(&d)).ok();
    let v = json!({"definitions": report::DEFINITIONS, "first_seed": first, "pairs": pairs, "matches_per_row": 2 * pairs,
        "command": std::env::args().collect::<Vec<_>>(), "program_sha256": program, "physics": physics(),
        "threads": rayon::current_num_threads(), "seconds": clock.elapsed().as_secs_f64(), "rows": rows});
    fs::write(out, serde_json::to_string_pretty(&v).unwrap()).unwrap()
}
/// `pass=5,far=2`
fn read_nudge(text: &str) -> Nudge {
    let mut n = Nudge { version: joint::NUDGE, ..Nudge::default() };
    for part in text.split(',') {
        let (k, v) = part.split_once('=').expect("as pass=5,far=2");
        *match k { "relay" => &mut n.relay, "catch" => &mut n.catch, "pass" => &mut n.pass, "far" => &mut n.far, _ => panic!("unknown nudge {k}") } = v.parse().expect("number")
    }
    n
}
/// The trial changes that a passing-only run from `centre` would make first, one per direction, each with its opposite.
/// They come from the search itself, which learns nothing here and plays no match.
fn trial_changes(centre: &Policy, seed: u32, trials: usize) -> Vec<[Policy; 2]> {
    let c = EsConfig { duels: trials, duel_seeds: 1, pools: 0, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(trials * 4 + 30, 0.) };
    let free = joint::passing_weights();
    let found = Mutex::new(vec![]);
    let first = Mutex::new(None);
    // One thread, so that the calls come in order.
    rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap().install(|| evolution_strategy(centre.clone(), seed, &c, |p, q, s| {
        // The first generation shares one fixture seed.
        if *first.lock().unwrap().get_or_insert(s) == s { found.lock().unwrap().push([p, q].map(|p| joint::hold_fixed(p, centre, &free))) }
        0.
    }));
    let found = found.into_inner().unwrap();
    assert_eq!(found.len(), trials);
    found
}
/// For choosing a nudge: signal and price of each, in development fixtures.
fn nudges(args: &[String]) {
    assert!(args.len() >= 7, "{USAGE}");
    let (out, path) = (&args[0], &args[5]);
    assert!(!Path::new(out).exists(), "refusing to overwrite {out}");
    let [first, trials, fixtures, pairs] = [1, 2, 3, 4].map(|k| args[k].parse::<u32>().expect("number"));
    println!("physics: {}", physics_name(physics()));
    held_out(path, "", first, fixtures + pairs, &mut BTreeSet::new());
    let s = load(path);
    assert_eq!(s.version, VERSIONS[1], "a joint coach");
    let source = s.champions.last().unwrap();
    let old = control(true, source);
    let rows: Vec<Value> = args[6..].iter().map(|text| {
        let n = read_nudge(text);
        let centre = joint::nudged(source, &n);
        let tried = trial_changes(&centre, first, trials as usize);
        // Passes per match of the changed side only, against its opposite as in a duel.
        let thrown: Vec<f64> = tried.par_iter().map(|[p, q]| {
            let (p, q) = (control(true, p), control(true, q));
            let panel = report::play_panel(&p, &q, first, fixtures);
            report::measures(&panel, 0).pointer("/passes/thrown").unwrap().as_f64().unwrap()
        }).collect();
        let share = thrown.iter().filter(|x| **x >= 1.).count() as f64 / trials as f64;
        let panel = report::play_panel(&control(true, &centre), &old, first + fixtures, pairs);
        let margins: Vec<f64> = panel.iter().map(report::margin).collect();
        let (mean, ci, _) = summary(&margins);
        let did = report::measures(&panel, 0);
        let x = |k: &str| did.pointer(k).unwrap().as_f64().unwrap();
        println!("{text}: {:.0}% of trials pass, mean {:.1}; itself {:.1} thrown, {:.1} relays, {:.1} stolen, {mean:+.1} +- {ci:.1} against its source",
            100. * share, thrown.iter().sum::<f64>() / trials as f64, x("/passes/thrown"), x("/passes/completed_relays"), x("/passes/stolen"));
        json!({"nudge": n, "trials_with_a_pass_per_match": share, "thrown_per_match_by_trial": thrown, "mean": mean, "ci95": ci, "margins": margins, "nudged": did})
    }).collect();
    let v = json!({"source": source_file(path), "physics": physics(), "first_seed": first, "trials": trials, "trial_fixtures": fixtures, "margin_first_seed": first + fixtures,
        "pairs": pairs, "sigma": EsConfig::for_budget(60_000, 0.).sigma, "command": std::env::args().collect::<Vec<_>>(), "rows": rows});
    fs::write(out, serde_json::to_string_pretty(&v).unwrap()).unwrap()
}
/// A tiny run, a round trip of its file and an interrupted copy that must end the same. Not a result.
fn smoke(dir: &str) {
    let h = Habits { hold: 1., space: 1. };
    // Runs that do not need each other go side by side.
    std::thread::scope(|t| for (joint, name) in [(false, "independent"), (true, "joint")] {
        t.spawn(move || smoke_one(joint, &Path::new(dir).join(name), Start::Fresh(h, None), None));
    });
    let source = Path::new(dir).join("independent/whole/s7.coach.json");
    let source = &source;
    let other = &Path::new(dir).join("joint/whole/s7.coach.json");
    std::thread::scope(|t| for (joint, name) in [(false, "independent-from"), (true, "joint-from"), (true, "joint-from-pair"), (true, "joint-passing")] { t.spawn(move || {
        let only = (name == "joint-passing").then_some(joint::ONLY_PASSING);
        let source = if only.is_some() { other } else { source };
        let begin = origin(source.to_str().unwrap(), name.ends_with("pair"));
        smoke_one(joint, &Path::new(dir).join(name), begin.clone(), only);
        let s = load(Path::new(dir).join(name).join("whole/s7.coach.json").to_str().unwrap());
        assert_eq!(s.physics, Some(*physics()));
        let Start::From(_, _, o) = begin else { unreachable!() };
        assert!(s.seen().is_superset(&o.fixture_seeds) && s.from == Some(o), "the source is not recorded")
    }); });
}
fn smoke_one(joint: bool, dir: &Path, begin: Start, only: Option<&str>) {
    let small = || EsConfig { duels: 8, duel_seeds: 2, pools: 4, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(160, 0.) };
    let (a, b) = (dir.join("whole"), dir.join("resumed"));
    let whole = train(joint, &a, 7, begin.clone(), only, None, small());
    assert_eq!(load(a.join("s7.coach.json").to_str().unwrap()).champions, whole.champions);
    assert_eq!((whole.callback_calls, whole.resumed_calls), (160, 0));
    fs::create_dir_all(&b).unwrap();
    fs::copy(a.join("s7.journal.json"), b.join("s7.journal.json")).unwrap();
    // Cut in the middle of a record, as a killed process may.
    fs::write(b.join("s7.journal"), &fs::read(a.join("s7.journal")).unwrap()[..16 * 70 + 5]).unwrap();
    let again = train(joint, &b, 7, begin, only, None, small());
    assert!(again.resumed_calls >= 70 && again.champions == whole.champions, "resumed run differs");
    check(joint, whole.champions.last().unwrap(), &whole.champions[0], 9, None);
    if let Some(o) = only {
        let free = joint::free_weights(o);
        let (a, b) = (whole.champions[0].weights(), whole.champions.last().unwrap().weights());
        for (k, f) in free.iter().enumerate() { assert!(*f || a[k] == b[k], "fixed weight {k} moved") }
        assert!(free.iter().enumerate().any(|(k, f)| *f && a[k] != b[k]))
    }
    if joint {
        // The pair rows take part in the search like any other.
        let half = whole.champions[0].weights().len() / 2;
        assert_ne!(whole.champions[0].weights()[half..], whole.champions.last().unwrap().weights()[half..])
    }
    println!("smoke ok, {}", if joint { "joint" } else { "independent" })
}
pub fn run(args: &[String], load_side: &dyn Fn(&str) -> Control) {
    match args.first().map(String::as_str) {
        Some("learn") => { learn(&args[1..], load_side); }
        Some("plan") => { learn_plan(&args[1..], PLAN_GENERATIONS); }
        Some("eval") => eval(&args[1..], load_side),
        Some("report") => report(&args[1..], load_side),
        Some("nudges") => nudges(&args[1..]),
        Some("smoke") => smoke(&args[1]),
        _ => eprintln!("{USAGE}"),
    }
}
