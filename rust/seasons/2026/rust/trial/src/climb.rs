//! Why does the trained coach never climb? Diagnosis only: nothing here is used by training or by a saved coach.
//! `Plan` overrides a joint coach by leaving chosen robots no option but the tower. `run` holds the commands.
use crate::coach::{self, KEEPS, WIDTH};
use crate::coach_joint::{self as joint, POLICY_ROWS, SHORTLIST_LIMIT};
use crate::decide::{Brain, Cand, FEATURES as BASE};
use crate::study::{ROSTER, lineup, mean_ci};
use crate::{trios, world::*, field::*};
use rayon::prelude::*;
use serde_json::{Value, json};
use sim_core::{Random, discovery::Policy};
use std::fs;

/// Who is sent to the tower and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// So many robots of the alliance, by the points they can expect, or one robot by its place.
    pub robots: usize,
    pub only: Option<usize>,
    /// Ordered while the time left is at most `from` and more than `to`. Outside that the coach is free.
    pub from: f64,
    pub to: f64,
    /// Instead of `from`: go when the time left is the rated way plus climb plus this.
    pub spare: Option<f64>,
    /// Under `spare`, set out only with the hopper at most this full.
    pub fill: f64,
    /// Highest level used. Of the levels that still fit the best one is taken.
    pub level: u8,
    /// Use that level even when it no longer fits (for timing).
    pub exact: bool,
    /// This robot does nothing but mark in TELEOP: 1 the coach picks whom, 2 the rival with most fuel near its hub,
    /// 3 it holds the rival zone (`TRIAL26_ZONE_JOB=1`).
    pub guard: Option<(usize, u8)>,
    /// The guard works only while the rival hub is lit: 1 always then, 2 only while the own hub is dark as well.
    pub lit_only: u8,
}
impl Plan {
    /// "k3,t12" | "k2,s1.5" | "l1" (level 1 at most) | "r1,t10,u9" (robot 1, free again below 9 s) | "x2" (exactly level 2)
    pub fn parse(s: &str) -> Self {
        let mut p = Plan { robots: 0, only: None, from: -1., to: -1., spare: None, fill: 1., level: 3, exact: false, guard: None, lit_only: 0 };
        for f in s.split(',') {
            let (k, v) = f.split_at(1);
            let n: f64 = v.parse().expect("number");
            match k {
                "k" => p.robots = n as usize,
                "r" => p.only = Some(n as usize),
                "t" => p.from = n,
                "u" => p.to = n,
                "s" => p.spare = Some(n),
                "f" => p.fill = n,
                "l" => p.level = n as u8,
                "g" => p.guard = Some((n as usize, 1)),
                "h" => p.guard = Some((n as usize, 2)),
                "z" => p.guard = Some((n as usize, 3)),
                "o" => p.lit_only = n as u8,
                "x" => (p.level, p.exact) = (n as u8, true),
                _ => panic!("unknown climb plan {s}"),
            }
        }
        p
    }
    fn picks(&self, w: &World, i: usize) -> bool {
        if let Some(k) = self.only { return i % 3 == k }
        // Expected points of the best level, then the quicker climb.
        let worth = |j: usize| {
            let t = w.hw[j].climb_time;
            (1..=self.level as usize).filter(|&l| t[l - 1] > 0.).map(|l| 10. * l as f64 * w.hw[j].climb_ok - t[l - 1]).fold(0., f64::max)
        };
        let side = i / 3;
        worth(i) > 0. && (side * 3..side * 3 + 3).filter(|&j| worth(j) > worth(i) || worth(j) == worth(i) && j < i).count() < self.robots
    }
    fn restrict(&self, w: &World, side: usize, lists: &mut [Vec<Cand>; 3]) {
        if w.auto() { return }
        if let Some((k, kind)) = self.guard && (self.lit_only == 0 || w.active(1 - side) && (self.lit_only == 1 || !w.active(side))) {
            let list = &mut lists[k];
            let worth = |c: &Cand| {
                let j = (1 - side) * 3 + c.target as usize;
                let home = (HUB.x - rel(1 - side, w.bots[j].b.p).x).max(-4.) / 4.;
                w.bots[j].load.len() as f64 / w.hw[j].hopper as f64 + home.min(0.) - 0.15 * c.travel + if c.same { 0.3 } else { 0. }
            };
            let mut marks: Vec<Cand> = list.iter().filter(|c| c.action == MARK && (c.target == ZONE) == (kind == 3)).copied().collect();
            if kind == 2 {
                marks.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
                marks.truncate(1);
            }
            if !marks.is_empty() { *list = marks }
        }
        for (k, list) in lists.iter_mut().enumerate() {
            let i = side * 3 + k;
            if self.guard.is_some_and(|g| g.0 == k) { continue }
            if !self.picks(w, i) || list.len() < 2 { continue }
            let can = |c: &&Cand| c.action == CLIMB && c.target <= self.level && (!self.exact || c.target == self.level);
            let held = match w.bots[i].tower { Tower::Going { level, .. } | Tower::On { level, .. } => level, _ => 0 };
            let under_way = held > 0 || w.bots[i].choice.action == CLIMB && !w.bots[i].done;
            // With spare time as the rule, the highest level that fits sets the moment.
            let best = list.iter().filter(can).filter(|c| {
                if held > 0 { return c.target == held }
                let need = c.travel + c.work;
                match self.spare { Some(_) => w.left() >= need + 0.2, None => self.exact || w.left() >= need + 0.2 }
            }).max_by(|a, b| a.qty.total_cmp(&b.qty)).copied();
            // If nothing fits any more, a robot under plan still goes for the first level.
            let Some(c) = best.or_else(|| list.iter().filter(can).min_by(|a, b| a.work.total_cmp(&b.work)).copied()) else { continue };
            let on = w.left() > self.to && match self.spare {
                Some(s) => under_way || best.is_some() && w.left() <= c.travel + c.work + s && w.bots[i].load.len() as f64 <= self.fill * w.hw[i].hopper as f64,
                None => w.left() <= self.from,
            };
            if on { *list = vec![c] }
        }
    }
}
/// `coach_joint::joint_decision` with the plan's robots restricted.
pub fn decision(w: &World, side: usize, p: &Policy, pairs: bool, plan: &Plan, rng: &mut Random) -> Option<[Choice; 3]> {
    if !joint::due_mask(w, side).iter().any(|&d| d) { return None }
    let mut lists = joint::joint_lists(w, side, p);
    plan.restrict(w, side, &mut lists);
    Some(joint::choose_joint(w, side, &lists, p, pairs, SHORTLIST_LIMIT, rng)?.0)
}
fn joint_policy(name: &str) -> Policy {
    match name.starts_with("hand=").then(|| side(name)).flatten().or_else(|| crate::coach_cli::side(name)) {
        Some(Brain::JointCoach { policy, pairs: true }) => policy,
        _ => panic!("{name}: not a joint coach with pairs"),
    }
}
/// A joint coach under a plan.
pub(crate) fn under(mut policy: Policy, plan: Plan) -> Brain {
    if plan.guard.is_some_and(|g| g.1 == 3) && !joint::has_zone_rows(&policy) {
        // Only the plan sends robots there, never the coach.
        policy = joint::with_zone_rows(&policy, [-8., 0., 0., 0.])
    }
    Brain::Climber { policy, pairs: true, plan }
}
/// `climber=PLAN=coach:FILE.json[:N]`, a joint coach under a plan, `zone=START=coach:FILE.json`, a coach given the zone job, or `hand=SPARE/GAIN/WEAK/FILL=coach:FILE.json`.
pub fn side(name: &str) -> Option<Brain> {
    if let Some(s) = name.strip_prefix("climber=") {
        let (plan, file) = s.split_once('=').expect("climber=PLAN=coach:FILE");
        return Some(under(joint_policy(file), Plan::parse(plan)));
    }
    if let Some(s) = name.strip_prefix("zone=") {
        let (start, file) = s.split_once('=').expect("zone=START=coach:FILE");
        return Some(coach_of(joint::with_zone_rows(&joint_policy(file), joint::zone_values(start))));
    }
    let (s, file) = name.strip_prefix("hand=")?.split_once('=').expect("hand=S/G/W/F=coach:FILE");
    let v: Vec<f64> = s.split('/').map(|x| x.parse().expect("number")).collect();
    Some(coach_of(hand_set(&joint_policy(file), v[0], v[1], v[2], v[3])))
}
fn coach_of(policy: Policy) -> Brain {
    Brain::JointCoach { policy, pairs: true }
}
fn weights(p: &Policy) -> Vec<f64> {
    serde_json::from_value(serde_json::to_value(p).unwrap()["weights"].take()).unwrap()
}
fn policy(weights: Vec<f64>) -> Policy {
    serde_json::from_value(json!({"actions": POLICY_ROWS, "features": WIDTH, "weights": weights})).unwrap()
}
/// Development seeds of this study. Everything else is refused.
fn dev(first: u32, n: u32) -> std::ops::Range<u32> {
    let r = first..first + n;
    assert!(r.start >= 635_000 && r.end <= 640_000 || r.start >= 73_501 && r.end <= 73_503, "climb seeds are 635000-639999 and 73501-73502");
    r
}
/// And none that a coach file was trained on.
fn fresh(name: &str, r: &std::ops::Range<u32>) {
    let Some((_, f)) = name.split_once("coach:") else { return };
    let path = format!("{}.json", f.split_once(".json").unwrap().0);
    let v: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(!v["fixture_seeds"].as_array().unwrap().iter().any(|s| r.contains(&(s.as_u64().unwrap() as u32))), "{path}: trained on these seeds")
}
fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (s, n) = v.fold((0., 0.), |(s, n), x| (s + x, n + 1.));
    if n > 0. { s / n } else { f64::NAN }
}
fn run_match<'a>(seed: u32, brains: [&Brain; 2], mut each: impl FnMut(&World)) -> World<'a> {
    let mut w = World::new(lineup(seed), seed, Physics::default());
    for tick in 0..(FINAL / DT).round() as usize {
        w.step(tick, brains);
        each(&w)
    }
    w.finish();
    w
}

// ---- 1. Is it offered?

fn offers(name: &str, first: u32, n: u32) {
    let p = joint_policy(name);
    let c = coach_of(p.clone());
    let rows: Vec<Vec<(usize, usize, [f64; 8])>> = dev(first, n).into_par_iter().map(|s| {
        let d = trios(s);
        let mut out = vec![];
        let mut tick = 0;
        run_match(s, [&c, &c], |w| {
            tick += 1;
            if tick % 10 != 0 || !w.enabled() || w.left() <= 0. { return }
            for i in 0..6 {
                let list = joint::joint_candidates(w, i);
                let open = list.len() > 1;
                let value: Vec<f64> = coach::inputs(w, i, &list).iter().zip(&list).map(|(x, c)| p.score_lanes(c.action as usize, x)).collect();
                let keep = joint::shortlist(&list, &value, SHORTLIST_LIMIT, &mut Random(7));
                let top = |climb: bool| list.iter().zip(&value).filter(|(c, _)| (c.action == CLIMB) == climb).map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max);
                let climbs = list.iter().filter(|c| c.action == CLIMB);
                let fits = climbs.clone().filter(|c| c.travel + c.work <= w.left()).count() as f64;
                let need = climbs.clone().map(|c| c.travel + c.work).fold(f64::INFINITY, f64::min);
                let offered = climbs.count() as f64;
                let both = open && offered > 0.;
                out.push((if w.auto() { 99 } else { (w.left() / 10.) as usize }, d[i], [open as u8 as f64, offered,
                    keep.iter().filter(|&&n| list[n].action == CLIMB).count() as f64, list.len() as f64, keep.len() as f64,
                    if both { top(true) - top(false) } else { f64::NAN }, if both { need } else { f64::NAN }, fits]))
            }
        });
        out
    }).collect();
    let all: Vec<_> = rows.into_iter().flatten().collect();
    println!("time left | open % | of open and able: offered % | kept % | a level fits % | options | shortlist | climb minus best other | best of that | quickest way+climb s");
    for band in (0..14).chain([99]) {
        let o: Vec<_> = all.iter().filter(|r| r.0 == band && r.2[0] > 0. && r.1 != 7).collect();
        if o.is_empty() { continue }
        let pc = |k: usize| 100. * mean(o.iter().map(|r| (r.2[k] > 0.) as u8 as f64));
        let fin = |k: usize| o.iter().map(move |r| r.2[k]).filter(|x| x.is_finite());
        println!("{} | {:.0} | {:.2} | {:.2} | {:.0} | {:.1} | {:.1} | {:.2} | {:.2} | {:.1}", if band == 99 { "AUTO".into() } else { format!("{}-{}", band * 10, band * 10 + 10) },
            100. * mean(all.iter().filter(|r| r.0 == band).map(|r| r.2[0])), pc(1), pc(2), pc(7), mean(fin(3)), mean(fin(4)), mean(fin(5)), fin(5).fold(f64::NEG_INFINITY, f64::max), mean(fin(6)))
    }
    println!("last 30 s by robot: samples, offered % of open, kept %, a level fits %");
    for (k, hw) in ROSTER.iter().enumerate() {
        let o: Vec<_> = all.iter().filter(|r| r.1 == k && r.0 < 3 && r.2[0] > 0.).collect();
        let pc = |n: usize| 100. * mean(o.iter().map(|r| (r.2[n] > 0.) as u8 as f64));
        println!("{} | {} | {:.1} | {:.1} | {:.1}", hw.name, o.len(), pc(1), pc(2), pc(7))
    }
}

// ---- 2. Can it finish?

#[derive(Clone, Copy)]
struct Try {
    robot: usize,
    /// Level at the end.
    end: u8,
    wait: f64,
    way: f64,
    rated: f64,
    slips: u32,
    /// Jobs other than a climb taken after the first order, and departures from the tower.
    left: u32,
    /// 0 on the tower at the wanted level, 1 never ordered, 2 on the way, 3 climbing, 4 other.
    last: usize,
}
fn attempt(p: &Policy, c: &Brain, plan: Plan, seed: u32, i: usize) -> Try {
    let me = Brain::Climber { policy: p.clone(), pairs: true, plan };
    let mut r = Try { robot: trios(seed)[i], end: 0, wait: f64::NAN, way: f64::NAN, rated: f64::NAN, slips: 0, left: 0, last: 1 };
    let (mut at, mut from, mut old) = (f64::NAN, f64::NAN, STAGE);
    let w = run_match(seed, if i < 3 { [&me, c] } else { [c, &me] }, |w| {
        if w.auto() || w.left() > plan.from || w.left() <= 0. { return }
        let b = &w.bots[i];
        let climbs = b.choice.action == CLIMB;
        if climbs && r.wait.is_nan() {
            r.wait = plan.from - w.left();
            at = w.left();
            r.rated = route(b.b.p, World::slot_place(i / 3, w.slot(i).unwrap_or(0)), w.hw[i].speed, w.hw[i].tall, &w.busy[i]).0
        }
        if !r.wait.is_nan() && !climbs && old == CLIMB { r.left += 1 }
        old = b.choice.action;
        if let Tower::Going { from: f, .. } = b.tower {
            if r.way.is_nan() { r.way = at - w.left() }
            if !from.is_nan() && f > from + 1e-9 { r.slips += 1 }
            from = f
        }
        r.last = if r.wait.is_nan() { 1 } else {
            match b.tower { Tower::On { .. } => 0, Tower::Going { .. } => 3, _ => if climbs { 2 } else { 4 } }
        }
    });
    r.end = w.level(i);
    r
}
fn finish(name: &str, first: u32, n: u32, level: u8, times: &[f64], once: bool) {
    let p = joint_policy(name);
    let c = coach_of(p.clone());
    let seeds: Vec<u32> = dev(first, n).collect();
    println!("level {level}\nT | tries | on tower at the end % | wait s | way s (rated) | slips, left per try | end: on the way %, climbing %, other %, no order %");
    let mut by = vec![vec![]; ROSTER.len()];
    for &t in times {
        let plan = |i: usize| Plan { robots: 0, only: Some(i % 3), from: t, to: if once { t - 1.1 } else { -1. }, spare: None, fill: 1., level, exact: true, guard: None, lit_only: 0 };
        let all: Vec<Try> = seeds.iter().flat_map(|&s| (0..6).map(move |i| (s, i))).filter(|&(s, i)| ROSTER[trios(s)[i]].climb_time[level as usize - 1] > 0.).collect::<Vec<_>>()
            .into_par_iter().map(|(s, i)| attempt(&p, &c, plan(i), s, i)).collect();
        let m = |f: &dyn Fn(&Try) -> f64| mean(all.iter().map(f).filter(|x| x.is_finite()));
        let pc = |f: &dyn Fn(&Try) -> bool| 100. * m(&|r| f(r) as u8 as f64);
        println!("{t} | {} | {:.0} | {:.2} | {:.2} ({:.2}) | {:.2} {:.2} | {:.0} {:.0} {:.0} {:.0}", all.len(), pc(&|r| r.end >= level), m(&|r| r.wait), m(&|r| r.way),
            m(&|r| if r.way.is_nan() { f64::NAN } else { r.rated }), m(&|r| r.slips as f64), m(&|r| r.left as f64), pc(&|r| r.last == 2), pc(&|r| r.last == 3), pc(&|r| r.last == 4), pc(&|r| r.last == 1));
        for (k, b) in by.iter_mut().enumerate() { b.push(100. * mean(all.iter().filter(|r| r.robot == k).map(|r| (r.end >= level) as u8 as f64))) }
    }
    println!("on tower at the end %, by robot and T {times:?}");
    for (hw, b) in ROSTER.iter().zip(&by) {
        if hw.climb_time[level as usize - 1] <= 0. { continue }
        println!("{} ({} s, {:.2}) | {}", hw.name, hw.climb_time[level as usize - 1], hw.climb_ok, b.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" | "))
    }
}

// ---- 3. What is it worth?

const CATS: [&str; 9] = ["auto fuel", "transition", "shifts", "endgame", "tower auto", "tower", "fouls drawn", "shots", "passes"];
fn cats(s: &Stats) -> [f64; 9] {
    [s.fuel_auto, s.fuel_transition, s.fuel_shifts, s.fuel_endgame, s.tower_auto, s.tower, s.fouls_drawn, s.shots, s.passes].map(f64::from)
}
struct Duel { margin: Vec<f64>, points: [[f64; 9]; 2], up: f64 }
fn duel(a: &Brain, b: &Brain, seeds: &std::ops::Range<u32>) -> Duel {
    let r: Vec<_> = seeds.clone().into_par_iter().map(|s| {
        let [x, y] = crate::study::pair(a, b, s, &Physics::default());
        let pts: [[f64; 9]; 2] = std::array::from_fn(|k| {
            let (u, v) = (cats(&x.stats[k]), cats(&y.stats[1 - k]));
            std::array::from_fn(|c| (u[c] + v[c]) / 2.)
        });
        let up = ((0..3).filter(|&i| x.level(i) > 0).count() + (3..6).filter(|&i| y.level(i) > 0).count()) as f64 / 2.;
        ((x.score[0] - x.score[1] + y.score[1] - y.score[0]) as f64 / 2., pts, up)
    }).collect();
    Duel { points: std::array::from_fn(|k| std::array::from_fn(|c| mean(r.iter().map(|x| x.1[k][c])))), up: mean(r.iter().map(|x| x.2)), margin: r.into_iter().map(|x| x.0).collect() }
}
fn sweep(out: &str, first: u32, n: u32, rows: &[String], load: &dyn Fn(&str) -> Brain) {
    assert!(!fs::exists(out).unwrap(), "refusing to overwrite {out}");
    let r = dev(first, n);
    println!("side v other | margin | robots on tower | tower points own / other | endgame fuel own / other | shifts fuel diff | auto and transition diff | fouls drawn diff");
    let all: Vec<Value> = rows.iter().map(|l| {
        let (a, b) = l.split_once("::").expect("A::B");
        fresh(a, &r);
        fresh(b, &r);
        let d = duel(&load(a), &load(b), &r);
        let (m, ci) = mean_ci(&d.margin);
        let [p, q] = &d.points;
        println!("{l} | {m:+.2} +- {ci:.2} | {:.2} | {:.1} / {:.1} | {:.1} / {:.1} | {:+.1} | {:+.1} | {:+.1}", d.up, p[5], q[5], p[3], q[3], p[2] - q[2], p[0] + p[1] + p[4] - q[0] - q[1] - q[4], p[6] - q[6]);
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        json!({"name": l, "margin": m, "ci95": ci, "on_tower": d.up, "points": d.points, "categories": CATS, "margins": d.margin})
    }).collect();
    fs::write(out, serde_json::to_string(&json!({"first_seed": first, "pairs": n, "command": std::env::args().collect::<Vec<_>>(), "rows": all})).unwrap()).unwrap()
}

/// One robot under the plan at a time: what the same match gains over no plan, by robot.
fn by_robot(name: &str, first: u32, n: u32, plans: &[String]) {
    let p = joint_policy(name);
    let c = coach_of(p.clone());
    let seeds = dev(first, n);
    println!("one robot under the plan: gain in margin +- 95 %, fuel given up, tower points, by robot");
    let plain: Vec<World> = seeds.clone().into_par_iter().map(|s| run_match(s, [&c, &c], |_| {})).collect();
    for l in plans {
        let all: Vec<(usize, f64, f64, f64)> = (0..n as usize * 6).into_par_iter().map(|k| {
            let (s, i, side) = (seeds.start + k as u32 / 6, k % 6, k % 6 / 3);
            let me = Brain::Climber { policy: p.clone(), pairs: true, plan: Plan { only: Some(i % 3), ..Plan::parse(l) } };
            let w = run_match(s, if side == 0 { [&me, &c] } else { [&c, &me] }, |_| {});
            let old = &plain[k / 6];
            let d = |w: &World| (w.score[side] - w.score[1 - side]) as f64;
            (trios(s)[i], d(&w) - d(old), old.stats[side].fuel_endgame as f64 - w.stats[side].fuel_endgame as f64, w.stats[side].tower as f64)
        }).collect();
        println!("{l}");
        for (k, hw) in ROSTER.iter().enumerate() {
            let g: Vec<_> = all.iter().filter(|r| r.0 == k).collect();
            if hw.climb_time[0] <= 0. || g.len() < 2 { continue }
            let (m, ci) = mean_ci(&g.iter().map(|r| r.1).collect::<Vec<_>>());
            println!("   {} {:?} | {} | {m:+.1} +- {ci:.1} | {:.1} | {:.1}", hw.name, hw.climb_time, g.len(), mean(g.iter().map(|r| r.2)), mean(g.iter().map(|r| r.3)))
        }
    }
}

// ---- 4. Does the search find it?

/// Same generator and weight scales as the trial changes in `rust/shared/es.rs`.
struct Draws(u64);
impl Draws {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        (-2. * (1. - self.unit()).ln()).sqrt() * (std::f64::consts::TAU * self.unit()).cos()
    }
}
const WIDE: usize = 3 * WIDTH + 5;
fn trial(centre: &[f64], rng: &mut Draws, sigma: f64) -> [Vec<f64>; 2] {
    let small = 1. / (WIDTH as f64).sqrt();
    let d: Vec<f64> = (0..centre.len()).map(|i| {
        let j = i % WIDE;
        rng.normal() * sigma * if j == 0 || j == WIDTH + 1 || j == 2 * WIDTH + 3 { 0.55 } else { small }
    }).collect();
    [1., -1.].map(|s| centre.iter().zip(&d).map(|(w, d)| (w + s * d).clamp(-8., 8.)).collect())
}
/// Random trial changes of the training's size against the unchanged coach. Where the change ever orders a climb, the
/// same change with the climb rows put back is played too, so the difference is what its climbing was worth.
fn explore(name: &str, first: u32, dirs: u32, fixtures: u32, sigma: f64) {
    let p = joint_policy(name);
    let centre = coach_of(p.clone());
    let r = dev(first, fixtures);
    let climb = CLIMB as usize;
    let centre_w = weights(&p);
    let rows: Vec<[f64; 5]> = (0..dirs).into_par_iter().flat_map_iter(|k| {
        let mut rng = Draws((first as u64) << 32 | k as u64);
        for _ in 0..8 { rng.unit(); }
        trial(&centre_w, &mut rng, sigma)
    }).map(|w| {
        // Margin, climb orders, robots that were ever up during teleop, robots up at the end.
        let play = |w: &[f64]| {
            let c = coach_of(policy(w.to_vec()));
            let mut s = [0.; 4];
            for seed in r.clone() {
                for side in 0..2 {
                    let mut up = [false; 3];
                    let w = run_match(seed, if side == 0 { [&c, &centre] } else { [&centre, &c] }, |w| {
                        for (k, u) in up.iter_mut().enumerate() { *u |= w.level(side * 3 + k) > 0 }
                    });
                    s[0] += (w.score[side] - w.score[1 - side]) as f64;
                    s[1] += w.stats[side].picks[climb] as f64;
                    s[2] += up.iter().filter(|u| **u).count() as f64;
                    s[3] += (side * 3..side * 3 + 3).filter(|&i| w.level(i) > 0).count() as f64
                }
            }
            s.map(|x| x / 2. / fixtures as f64)
        };
        let s = play(&w);
        let without = if s[1] > 0. {
            let mut q = w.clone();
            for row in [climb, ACTIONS + climb] { q[row * WIDE..(row + 1) * WIDE].copy_from_slice(&centre_w[row * WIDE..(row + 1) * WIDE]) }
            play(&q)[0]
        } else { s[0] };
        [s[0], s[1], s[2], s[3], without]
    }).collect();
    let n = rows.len();
    println!("{name}: {dirs} directions both ways, sigma {sigma}, {fixtures} fixtures each from {first}");
    let show = |what: &str, f: &dyn Fn(&[f64; 5]) -> bool| {
        let g: Vec<_> = rows.iter().filter(|r| f(r)).collect();
        let stat = |f: &dyn Fn(&[f64; 5]) -> f64| if g.len() > 1 { mean_ci(&g.iter().map(|r| f(r)).collect::<Vec<_>>()) } else { (f64::NAN, f64::NAN) };
        let ((a, ac), (m, mc)) = (stat(&|r| r[0]), stat(&|r| r[0] - r[4]));
        println!("{what}: {} of {n} ({:.1} %), margin {a:+.1} +- {ac:.1}, due to the climb rows {m:+.1} +- {mc:.1}, orders {:.2}, ever up {:.2}, up at the end {:.2} per match",
            g.len(), 100. * g.len() as f64 / n as f64, mean(g.iter().map(|r| r[1])), mean(g.iter().map(|r| r[2])), mean(g.iter().map(|r| r[3])))
    };
    show("all", &|_| true);
    show("never ordered", &|r| r[1] == 0.);
    show("ordered", &|r| r[1] > 0.);
    show("completed any", &|r| r[2] > 0.);
    show("on the tower at the end, any", &|r| r[3] > 0.);
    show("on the tower at the end, 0.5 or more per match", &|r| r[3] >= 0.5);
    show("climb rows better by over 5 points", &|r| r[0] - r[4] > 5.);
}

// ---- 5. Can the policy say it?

/// The coach with new climb rows set by hand: go when the spare time after way and climb falls below `spare` seconds,
/// sooner for a robot with a small hopper and slow shooter (`weak`) and with an empty hopper (`fill`), and stay up.
pub fn hand_set(p: &Policy, spare: f64, gain: f64, weak: f64, fill: f64) -> Policy {
    let mut w = weights(p);
    let climb = CLIMB as usize;
    for row in [climb, ACTIONS + climb] { w[row * WIDE..(row + 1) * WIDE].fill(0.) }
    let single = &mut w[climb * WIDE..(climb + 1) * WIDE];
    // Inputs: 0 load, 5 auto, 9 shooter, 14 spare time / 15, KEEPS the present job, then hopper and "on the tower".
    single[0] = -8.;
    single[1 + KEEPS] = 8.;
    single[1 + BASE + 12] = 8.;
    let (a, b) = single[1 + WIDTH..].split_at_mut(WIDTH + 2);
    a[0] = gain;
    // The other jobs are worth about 5, so at the chosen moment the climb must be too.
    a[1] = (8. * spare / 15. + 13. / gain - 1.15 * weak - 0.6 * fill - 4.).clamp(-8., 8.);
    a[2] = -fill;
    a[2 + 5] = -4.;
    a[2 + 9] = -weak;
    a[2 + 14] = -8.;
    a[2 + BASE + 4] = -weak;
    // Too late: take it all back and more.
    b[0] = -8.;
    b[2 + 14] = -8.;
    policy(w)
}
fn save(out: &str, name: &str) {
    assert!(!fs::exists(out).unwrap(), "refusing to overwrite {out}");
    let Some(Brain::JointCoach { policy: p, .. }) = side(name).filter(|_| name.starts_with("hand=")) else { panic!("hand=...") };
    let (_, file) = name.split_once("coach:").unwrap();
    let mut v: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    v["hand_set"] = json!({"warning": "NOT A TRAINED COACH. The two climb rows were written by hand as evidence that the policy can express a late climb. All else, this file's training record included, belongs to the source.",
        "source": file, "side": name, "command": std::env::args().collect::<Vec<_>>()});
    v["champions"] = json!([p]);
    fs::write(out, serde_json::to_vec(&v).unwrap()).unwrap();
    println!("{out}")
}
pub fn run(a: &[String], load: &dyn Fn(&str) -> Brain) {
    let num = |k: usize| a[k].parse::<u32>().expect("number");
    match a.first().map(String::as_str) {
        Some("offers") => { fresh(&a[1], &dev(num(2), num(3))); offers(&a[1], num(2), num(3)) }
        Some(c @ ("finish" | "order-once")) => {
            fresh(&a[1], &dev(num(2), num(3)));
            finish(&a[1], num(2), num(3), num(4) as u8, &a[5..].iter().map(|x| x.parse().unwrap()).collect::<Vec<_>>(), c == "order-once")
        }
        Some("sweep") => sweep(&a[1], num(2), num(3), &a[4..], load),
        Some("by-robot") => { fresh(&a[1], &dev(num(2), num(3))); by_robot(&a[1], num(2), num(3), &a[4..]) }
        Some("explore") => { fresh(&a[1], &dev(num(2), num(4))); explore(&a[1], num(2), num(3), num(4), a[5].parse().unwrap()) }
        Some("hand-set") => save(&a[1], &a[2]),
        _ => println!("climb offers COACH SEED N | finish COACH SEED N LEVEL T.. | order-once COACH SEED N LEVEL T.. | sweep OUT SEED PAIRS A::B.. | by-robot COACH SEED N PLAN.. | explore COACH SEED DIRECTIONS FIXTURES SIGMA | hand-set OUT hand=S/G/W/F=COACH
COACH is coach:FILE.json[:N]. sides: climber=PLAN=COACH (see Plan::parse) | hand=SPARE/GAIN/WEAK/FILL=COACH | any other side"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coach::Habits;
    /// An idle plan must leave the coach's matches as they are.
    #[test]
    fn a_plan_that_never_acts_changes_nothing() {
        let p = joint::founder(Habits { hold: 1., space: 1. });
        let (a, b) = (coach_of(p.clone()), Brain::Climber { policy: p, pairs: true, plan: Plan::parse("k3,t-1") });
        for s in 73501..73503 {
            let text = |x: &Brain| {
                let w = play(lineup(s), s, [x, &a], &Physics::default(), true);
                serde_json::to_string(&json!([w.score, w.stats, w.log, w.frames])).unwrap()
            };
            assert_eq!(text(&a), text(&b))
        }
    }
    #[test]
    fn a_plan_gets_robots_up() {
        let p = joint::founder(Habits { hold: 1., space: 1. });
        let (a, b) = (coach_of(p.clone()), Brain::Climber { policy: p, pairs: true, plan: Plan::parse("k2,t25,l1") });
        let up: usize = (635_000..635_010).map(|s| {
            let w = play(lineup(s), s, [&b, &a], &Physics::default(), false);
            (0..3).filter(|&i| w.level(i) > 0).count()
        }).sum();
        assert!(up >= 16, "{up} of 20")
    }
}
