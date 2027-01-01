//! Why does the trained coach never climb? Diagnosis only: nothing here is used by training or by a saved coach.
//! `Plan` overrides a joint coach by leaving chosen robots no option but the chain. `run` holds the commands.
use crate::{ROSTER, control::*, draft, joint::{self, Actor, JOINT_WIDTH, ROWS, Who}, play::*, world::*};
use crate::coach::trip;
use drive_coach::{Task, assign_bounded};
use rayon::prelude::*;
use serde_json::{Value, json};
use sim_core::{Random, discovery::Policy};
use std::{cell::RefCell, collections::BTreeSet, fs};

/// Who is sent to the chain and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// The so many quickest climbers of the alliance, or one robot by its place.
    pub robots: usize,
    pub only: Option<usize>,
    /// Ordered while the time left is at most `from` and more than `to`. Outside that the coach is free.
    pub from: f64,
    pub to: f64,
    /// Instead of `from`: go when the time left is the rated way plus climb plus this, without and with a note.
    pub spare: Option<[f64; 2]>,
    /// Points for joining a partner's chain. Zero takes the nearest place.
    pub share: f64,
}
impl Plan {
    /// "k3,t12" | "k2,s1.5" | "k3,s4/1" (empty/loaded) | "r1,t10,u9.5" (robot 1, free again below 9.5 s), "h0" no sharing
    pub fn parse(s: &str) -> Self {
        let mut p = Plan { robots: 0, only: None, from: -1., to: -1., spare: None, share: 1. };
        for f in s.split(',') {
            let (k, v) = f.split_at(1);
            let n = || v.parse::<f64>().expect("number");
            match k {
                "k" => p.robots = n() as usize,
                "r" => p.only = Some(n() as usize),
                "t" => p.from = n(),
                "u" => p.to = n(),
                "h" => p.share = n(),
                "s" => {
                    let (a, b) = v.split_once('/').unwrap_or((v, v));
                    p.spare = Some([a, b].map(|x| x.parse().expect("number")))
                }
                _ => panic!("unknown climb plan {s}"),
            }
        }
        p
    }
    fn picks(&self, w: &World, i: usize) -> bool {
        if let Some(k) = self.only { return i % 3 == k }
        let side = i / 3;
        let key = |j: usize| (w.bots[j].rated.climb.0, j);
        (side * 3..side * 3 + 3).filter(|&j| key(j) < key(i)).count() < self.robots
    }
    /// Leaves one climb to every robot whose time has come. Other robots keep all their options.
    pub fn restrict(&self, w: &World, side: usize, team: &mut [Actor]) {
        if w.auto() { return }
        let mut taken: Vec<usize> = vec![];
        for a in team.iter_mut() {
            let Who::Robot(i) = a.who else { continue };
            let b = &w.bots[i];
            if !self.picks(w, i) || a.options.len() < 2 && b.stage.is_none() { continue }
            let quick = a.options.iter().filter(|c| c.act == CLIMB).map(|c| trip(b, CLIMB, c.p)).fold(f64::INFINITY, f64::min);
            let from = self.spare.map_or(self.from, |s| quick + b.rated.climb.0 + s[b.note.is_some() as usize]);
            let under_way = b.stage.is_some() || b.job.is_some_and(|j| j.act == CLIMB);
            let on = w.rem() > self.to && (w.rem() <= from || self.spare.is_some() && under_way);
            if !on { continue }
            let present = a.now && a.options[0].act == CLIMB;
            let best = if present { Some(0) } else {
                let worth = |c: &Cand| {
                    let mates = w.bots[side * 3..side * 3 + 3].iter().enumerate().filter(|(k, o)| side * 3 + k != i
                        && (o.stage.is_some_and(|s| s.0 == c.target / 2)
                            || o.job.is_some_and(|j| j.act == CLIMB && j.target / 2 == c.target / 2))).count()
                        + taken.iter().filter(|t| **t / 2 == c.target / 2).count();
                    self.share * (mates > 0) as u8 as f64 - 0.5 * trip(b, CLIMB, c.p)
                };
                let free = |c: &Cand| c.act == CLIMB && !taken.contains(&c.target)
                    && !(side * 3..side * 3 + 3).any(|j| j != i && w.bots[j].job.is_some_and(|k| k.act == CLIMB && k.target == c.target));
                (0..a.options.len()).filter(|&n| free(&a.options[n])).max_by(|&x, &y| worth(&a.options[x]).total_cmp(&worth(&a.options[y])))
            };
            if let Some(n) = best {
                let c = a.options[n];
                taken.push(c.target);
                a.now = present;
                a.options = vec![c]
            }
        }
    }
}
/// `climber=PLAN=FILE.coach.json[@N]`: a joint coach under a plan.
pub fn side(name: &str) -> Option<Control> {
    let (plan, file) = name.strip_prefix("climber=")?.split_once('=').expect("climber=PLAN=FILE");
    Some(Control::Climber(joint_policy(file), Plan::parse(plan)))
}
pub(crate) fn joint_policy(file: &str) -> Policy {
    match hand_side(file).or_else(|| crate::coach_cli::side(file)) {
        Some(Control::Joint(p)) => p,
        _ => panic!("{file}: not a joint coach"),
    }
}
pub(crate) fn policy(weights: Vec<f64>) -> Policy {
    serde_json::from_value(json!({"actions": ROWS, "features": JOINT_WIDTH, "weights": weights})).unwrap()
}
/// Development seeds of this study. Everything else is refused.
fn dev(first: u32, n: u32) -> std::ops::Range<u32> {
    let r = first..first + n;
    assert!(r.start >= 615_000 && r.end <= 620_000 || r.start >= 73_501 && r.end <= 73_503, "climb seeds are 615000-619999 and 73501-73502");
    r
}
/// The same with the seeds a coach file was trained on.
fn fresh(file: &str, r: &std::ops::Range<u32>) {
    let path = file.rsplit('=').next().unwrap().split('@').next().unwrap();
    if !path.ends_with(".json") { return }
    let v: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    for s in [&v["fixture_seeds"], &v["from"]["fixture_seeds"]] {
        let hit = s.as_array().is_some_and(|l| l.iter().any(|s| r.contains(&(s.as_u64().unwrap() as u32))));
        assert!(!hit, "{path}: trained on these seeds")
    }
}
fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (s, n) = v.fold((0., 0.), |(s, n), x| (s + x, n + 1.));
    if n > 0. { s / n } else { f64::NAN }
}

// ---- 1. Is it offered?

/// Options of `team` that the shortlist of the joint coach keeps. The pair table is asked about exactly those.
fn kept(w: &World, team: &[Actor], p: &Policy) -> Vec<BTreeSet<usize>> {
    let tasks: Vec<Vec<Task>> = team.iter()
        .map(|a| a.options.iter().map(|c| Task { kind: c.act, features: joint::single(w, c).to_vec() }).collect()).collect();
    let seen = RefCell::new(vec![BTreeSet::new(); team.len()]);
    let mut r = Random(7);
    assign_bounded(&tasks, KINDS, JOINT_WIDTH, |row, x| if row < KINDS { p.score_lanes(row, x) } else { 0. },
        |i, a, j, b, _| { let mut s = seen.borrow_mut(); s[i].insert(a); s[j].insert(b); },
        |_| true, || r.draw(), joint::LIMIT,
        |i, a| { let c = &team[i].options[a]; matches!(c.act, PASS | MEET) || matches!(w.notes.get(c.target), Some(Note::Pass { .. })) && c.act == PICK });
    seen.into_inner()
}
fn offers(file: &str, first: u32, n: u32) {
    let p = joint_policy(file);
    let c = Control::Joint(p.clone());
    // Time left in bands of ten seconds: robots seen, open, offered, kept, options, kept options, value gap, climbs reachable
    let rows: Vec<Vec<(usize, usize, [f64; 8])>> = dev(first, n).into_par_iter().map(|s| {
        let d = draft(s);
        let mut w = World::new(d.map(|k| &ROSTER[k]), [&c, &c], s, false);
        let mut out = vec![];
        while w.tick < TICKS {
            w.step();
            if w.tick % 10 != 0 || w.tick >= TICKS { continue }
            for side in 0..2 {
                let team = w.actors(side);
                let keep = kept(&w, &team, &p);
                for (a, k) in team.iter().zip(&keep) {
                    let Who::Robot(i) = a.who else { continue };
                    let value = |c: &Cand| p.score_lanes(c.act, &joint::single(&w, c));
                    let top = |climb: bool| a.options.iter().filter(|c| (c.act == CLIMB) == climb).map(value).fold(f64::NEG_INFINITY, f64::max);
                    let open = a.options.len() > 1;
                    let offered = a.options.iter().filter(|c| c.act == CLIMB).count() as f64;
                    let need = w.bots[i].rated.climb.0 + a.options.iter().filter(|c| c.act == CLIMB).map(|c| trip(&w.bots[i], CLIMB, c.p)).fold(f64::INFINITY, f64::min);
                    let band = if w.auto() { 99 } else { (w.rem() / 10.) as usize };
                    out.push((band, d[i], [open as u8 as f64, offered, k.iter().filter(|&&n| a.options[n].act == CLIMB).count() as f64,
                        a.options.len() as f64, k.len() as f64, if open && offered > 0. { top(true) - top(false) } else { f64::NAN }, need, if open && offered > 0. { top(false) } else { f64::NAN }]))
                }
            }
        }
        out
    }).collect();
    let all: Vec<_> = rows.into_iter().flatten().collect();
    println!("time left | open % | of open: offered % | kept % | options | shortlist | climb minus best other | best of that | best other value | way+climb s");
    for band in (0..14).chain([99]) {
        let g: Vec<_> = all.iter().filter(|r| r.0 == band).collect();
        if g.is_empty() { continue }
        let o: Vec<_> = g.iter().filter(|r| r.2[0] > 0.).collect();
        let pc = |k: usize| 100. * mean(o.iter().map(|r| (r.2[k] > 0.) as u8 as f64));
        let gap: Vec<f64> = o.iter().map(|r| r.2[5]).filter(|x| x.is_finite()).collect();
        println!("{} | {:.0} | {:.2} | {:.2} | {:.1} | {:.1} | {:.2} | {:.2} | {:.2} | {:.1}", if band == 99 { "AUTO".into() } else { format!("{}-{}", band * 10, band * 10 + 10) },
            100. * mean(g.iter().map(|r| r.2[0])), pc(1), pc(2), mean(o.iter().map(|r| r.2[3])), mean(o.iter().map(|r| r.2[4])),
            mean(gap.iter().copied()), gap.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            mean(o.iter().map(|r| r.2[7]).filter(|x| x.is_finite())), mean(o.iter().map(|r| r.2[6]).filter(|x| x.is_finite())))
    }
    println!("last 30 s by robot: offered % of open, kept %");
    for k in 0..ROSTER.len() {
        let o: Vec<_> = all.iter().filter(|r| r.1 == k && r.0 < 3 && r.2[0] > 0.).collect();
        println!("{} | {} | {:.1} | {:.1}", ROSTER[k].name, o.len(), 100. * mean(o.iter().map(|r| (r.2[1] > 0.) as u8 as f64)), 100. * mean(o.iter().map(|r| (r.2[2] > 0.) as u8 as f64)))
    }
}

// ---- 2. Can it finish?

#[derive(Clone, Copy, Default)]
struct Try {
    robot: usize,
    end: bool,
    /// Ever on the chain.
    up: bool,
    slips: u32,
    stuck: u32,
    /// Jobs other than a climb taken after the first order.
    left: u32,
    /// Climb orders replaced before work began, by another place or job.
    swaps: u32,
    pushed: u32,
    touched: f64,
    /// Seconds from T to the order, from order to work, and the rated way at the order.
    wait: f64,
    way: f64,
    rated: f64,
    /// At the buzzer: 0 on the chain, 1 never ordered, 2 on the way, 3 climbing, 4 other.
    last: usize,
}
fn attempt(c: &Control, plan: Plan, seed: u32, i: usize) -> Try {
    let Control::Joint(p) = c else { unreachable!() };
    let me = Control::Climber(p.clone(), plan);
    let d = draft(seed);
    let mut w = World::new(d.map(|k| &ROSTER[k]), if i < 3 { [&me, c] } else { [c, &me] }, seed, false);
    let mut r = Try { robot: d[i], wait: f64::NAN, way: f64::NAN, rated: f64::NAN, ..Default::default() };
    let (mut old, mut at): (Option<Job>, f64) = (None, f64::NAN);
    while w.tick < TICKS {
        w.step();
        if w.rem() > plan.from { continue }
        let (b, j) = (&w.bots[i], w.bots[i].job);
        r.up |= b.stage.is_some();
        let climb = |j: Option<Job>| j.filter(|j| j.act == CLIMB);
        if climb(j).is_some() && r.wait.is_nan() {
            r.wait = plan.from - w.rem();
            r.rated = trip(b, CLIMB, j.unwrap().p);
            at = w.rem()
        }
        if climb(j).is_some_and(|j| j.working) && r.way.is_nan() { r.way = at - w.rem() }
        if b.touched && climb(j).is_some_and(|j| j.working) && b.stage.is_none() { r.touched += DT }
        if let Some(o) = climb(old) && b.stage.is_none() {
            match j {
                // A failed job can be replaced within the same step.
                Some(n) if n.act == CLIMB && n.target == o.target && n.since == o.since => r.pushed += (o.working && !n.working) as u32,
                _ if o.working && o.left <= 2. * DT => r.slips += 1,
                _ if b.still() >= 20 => r.stuck += 1,
                _ => r.swaps += 1,
            }
        }
        if !r.wait.is_nan() && let Some(n) = j && n.act != CLIMB && old.is_none_or(|o| o.act == CLIMB) { r.left += 1 }
        old = j
    }
    let b = &w.bots[i];
    r.end = b.stage.is_some();
    r.last = if r.end { 0 } else if r.wait.is_nan() { 1 } else {
        match b.job { Some(j) if j.act == CLIMB => if j.working { 3 } else { 2 }, _ => 4 }
    };
    r
}
fn finish(file: &str, first: u32, n: u32, times: &[f64], once: bool) {
    let c = Control::Joint(joint_policy(file));
    let seeds: Vec<u32> = dev(first, n).collect();
    println!("T | tries | on chain at the end % | ever up % | wait s | way s (rated) | slips, stuck, swaps, pushed off, left per try | touched s | end: on the way %, climbing %, other %, no order %");
    let mut by = vec![vec![]; ROSTER.len()];
    for &t in times {
        let all: Vec<Try> = seeds.iter().flat_map(|&s| (0..6).map(move |i| (s, i))).collect::<Vec<_>>().into_par_iter()
            .map(|(s, i)| attempt(&c, Plan { robots: 0, only: Some(i % 3), from: t, to: if once { t - 0.6 } else { -1. }, spare: None, share: 1. }, s, i)).collect();
        let m = |f: &dyn Fn(&Try) -> f64| mean(all.iter().map(f).filter(|x| x.is_finite()));
        let pc = |f: &dyn Fn(&Try) -> bool| 100. * m(&|r| f(r) as u8 as f64);
        println!("{t} | {} | {:.0} | {:.0} | {:.2} | {:.2} ({:.2}) | {:.2} {:.2} {:.2} {:.2} {:.2} | {:.2} | {:.0} {:.0} {:.0} {:.0}", all.len(), pc(&|r| r.end), pc(&|r| r.up),
            m(&|r| r.wait), m(&|r| r.way), m(&|r| if r.way.is_nan() { f64::NAN } else { r.rated }), m(&|r| r.slips as f64), m(&|r| r.stuck as f64), m(&|r| r.swaps as f64), m(&|r| r.pushed as f64), m(&|r| r.left as f64),
            m(&|r| r.touched), pc(&|r| r.last == 2), pc(&|r| r.last == 3), pc(&|r| r.last == 4), pc(&|r| r.last == 1));
        for (k, b) in by.iter_mut().enumerate() { b.push(100. * mean(all.iter().filter(|r| r.robot == k).map(|r| r.end as u8 as f64))) }
    }
    println!("on chain at the end %, by robot and T {times:?}");
    for (k, b) in by.iter().enumerate() {
        println!("{} (climb {} s, {:.2}) | {}", ROSTER[k].name, ROSTER[k].climb.0, ROSTER[k].climb.1, b.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" | "))
    }
}

// ---- 3. What is it worth?

pub(crate) struct Duel { margin: Vec<f64>, points: [[f64; CATS]; 2], ok: f64, up: f64 }
pub(crate) fn duel(a: &Control, b: &Control, seeds: &std::ops::Range<u32>) -> Duel {
    let r: Vec<_> = seeds.clone().into_par_iter().map(|s| {
        let (x, y) = (game(a, b, s, false), game(b, a, s, false));
        let (u, v) = (x.score(), y.score());
        let pts = std::array::from_fn::<[f64; CATS], 2, _>(|k| std::array::from_fn(|c| (x.stats.points[k][c] + y.stats.points[1 - k][c]) / 2.));
        let up = (x.bots[..3].iter().filter(|b| b.stage.is_some()).count() + y.bots[3..].iter().filter(|b| b.stage.is_some()).count()) as f64 / 2.;
        ((u[0] - u[1] + v[1] - v[0]) / 2., pts, (x.stats.hit[0][CLIMB] + y.stats.hit[1][CLIMB]) as f64 / 2., up)
    }).collect();
    Duel {
        points: std::array::from_fn(|k| std::array::from_fn(|c| mean(r.iter().map(|x| x.1[k][c])))),
        ok: mean(r.iter().map(|x| x.2)), up: mean(r.iter().map(|x| x.3)), margin: r.into_iter().map(|x| x.0).collect(),
    }
}
/// Stage points: park, onstage, spotlit, harmony, trap.
fn stage(p: &[f64; CATS]) -> f64 { p[6..=10].iter().sum() }
pub(crate) fn row(name: &str, d: &Duel) -> Value {
    let (m, ci) = interval(&d.margin);
    let p = &d.points;
    println!("{name} | {m:+.2} +- {ci:.2} | {:.2} | {:.1} / {:.1} | {:+.1} | {:+.1} | {:+.1} | {:.1}", d.up, stage(&p[0]), stage(&p[1]),
        p[0][4] + p[0][5] - p[1][4] - p[1][5], p[0][3] - p[1][3], p[0][1] + p[0][2] + p[0][0] - p[1][1] - p[1][2] - p[1][0], p[0][11] - p[1][11]);
    json!({"name": name, "margin": m, "ci95": ci, "on_chain": d.up, "climbs": d.ok, "points": p, "categories": CAT, "margins": d.margin})
}
fn sweep(out: &str, first: u32, n: u32, rows: &[String], load: &dyn Fn(&str) -> Control) {
    assert!(!fs::exists(out).unwrap(), "refusing to overwrite {out}");
    let r = dev(first, n);
    println!("side v other | margin | robots on chain | stage points own / other | speaker diff | amp diff | auto diff | fouls won diff");
    let all: Vec<Value> = rows.iter().map(|l| {
        let (a, b) = l.split_once("::").expect("A::B");
        for f in [a, b] { fresh(f.rsplit('=').next().unwrap(), &r) }
        let v = row(l, &duel(&load(a), &load(b), &r));
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        v
    }).collect();
    fs::write(out, serde_json::to_string(&json!({"first_seed": first, "pairs": n, "command": std::env::args().collect::<Vec<_>>(), "rows": all})).unwrap()).unwrap()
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
const WIDE: usize = 3 * JOINT_WIDTH + 5;
fn trial(centre: &[f64], rng: &mut Draws, sigma: f64) -> [Vec<f64>; 2] {
    let small = 1. / (JOINT_WIDTH as f64).sqrt();
    let d: Vec<f64> = (0..centre.len()).map(|i| {
        let j = i % WIDE;
        rng.normal() * sigma * if j == 0 || j == JOINT_WIDTH + 1 || j == 2 * JOINT_WIDTH + 3 { 0.55 } else { small }
    }).collect();
    [1., -1.].map(|s| centre.iter().zip(&d).map(|(w, d)| (w + s * d).clamp(-8., 8.)).collect())
}
/// Random trial changes of the training's size against the unchanged coach. Where the change ever orders a climb, the
/// same change with the climb rows put back is played too, so the difference is what its climbing was worth.
fn explore(file: &str, first: u32, dirs: u32, fixtures: u32, sigma: f64) {
    let p = joint_policy(file);
    let centre = Control::Joint(p.clone());
    let r = dev(first, fixtures);
    let rows: Vec<[f64; 6]> = (0..dirs).into_par_iter().flat_map_iter(|k| {
        let mut rng = Draws((first as u64) << 32 | k as u64);
        for _ in 0..8 { rng.unit(); }
        trial(p.weights(), &mut rng, sigma)
    }).map(|w| {
        let play = |w: &[f64]| {
            let c = Control::Joint(policy(w.to_vec()));
            let mut s = [0.; 4];
            for seed in r.clone() {
                let (x, y) = (game(&c, &centre, seed, false), game(&centre, &c, seed, false));
                let (u, v) = (x.score(), y.score());
                s[0] += (u[0] - u[1] + v[1] - v[0]) / 2.;
                s[1] += (x.stats.chosen[0][CLIMB] + y.stats.chosen[1][CLIMB]) as f64 / 2.;
                s[2] += (x.stats.hit[0][CLIMB] + y.stats.hit[1][CLIMB]) as f64 / 2.;
                s[3] += (x.bots[..3].iter().filter(|b| b.stage.is_some()).count() + y.bots[3..].iter().filter(|b| b.stage.is_some()).count()) as f64 / 2.;
            }
            s.map(|x| x / fixtures as f64)
        };
        let s = play(&w);
        let without = if s[1] > 0. {
            let mut q = w.clone();
            for row in [CLIMB, KINDS + CLIMB] { q[row * WIDE..(row + 1) * WIDE].copy_from_slice(&p.weights()[row * WIDE..(row + 1) * WIDE]) }
            play(&q)[0]
        } else { s[0] };
        [s[0], s[1], s[2], s[3], without, 0.]
    }).collect();
    let n = rows.len();
    let show = |name: &str, f: &dyn Fn(&[f64; 6]) -> bool| {
        let g: Vec<_> = rows.iter().filter(|r| f(r)).collect();
        let gain: Vec<f64> = g.iter().map(|r| r[0] - r[4]).collect();
        let (m, ci) = if g.len() > 1 { interval(&gain) } else { (f64::NAN, f64::NAN) };
        let (a, aci) = if g.len() > 1 { interval(&g.iter().map(|r| r[0]).collect::<Vec<_>>()) } else { (f64::NAN, f64::NAN) };
        println!("{name}: {} of {n} ({:.1} %), margin {a:+.2} +- {aci:.2}, due to the climb rows {m:+.2} +- {ci:.2}, orders {:.2}, climbs {:.2}, at the end {:.2} per match",
            g.len(), 100. * g.len() as f64 / n as f64, mean(g.iter().map(|r| r[1])), mean(g.iter().map(|r| r[2])), mean(g.iter().map(|r| r[3])))
    };
    println!("{file}: {dirs} directions both ways, sigma {sigma}, {fixtures} fixtures each from {first}");
    show("all", &|_| true);
    show("never ordered", &|r| r[1] == 0.);
    show("ordered", &|r| r[1] > 0.);
    show("completed any", &|r| r[2] > 0.);
    show("on the chain at the end, any", &|r| r[3] > 0.);
    show("on the chain at the end, 0.5 or more per match", &|r| r[3] >= 0.5);
    show("climb rows better by over a point", &|r| r[0] - r[4] > 1.);
}

// ---- 5. Can the policy say it?

/// The coach with new climb rows set by hand: go when the time left falls below the way plus climb plus `empty`
/// (or `loaded` with a note), stay up, prefer a partner's chain by `share`, never two robots on one place.
///
/// The way in the hinge is a line through the robot's own place, not the travel input. Travel belongs to the option:
/// raising the value with it would start far robots sooner, but also send every robot to its farthest chain.
pub fn hand_set(p: &Policy, empty: f64, loaded: f64, share: f64, gain: f64) -> Policy {
    let mut w = p.weights().to_vec();
    for row in [CLIMB, KINDS + CLIMB] { w[row * WIDE..(row + 1) * WIDE].fill(0.) }
    let single = &mut w[CLIMB * WIDE..(CLIMB + 1) * WIDE];
    // Inputs: 0 travel, 4 note, 7 2exp(-rem/12)-1, 20 own place along the field, 21 partners on the chain minus 1,
    // 22 present job, 29 climb time ((s-4.6)/1.4), 36 on the chain.
    single[0] = -8. + share;
    single[1] = -1.5;
    single[1 + 21] = share;
    single[1 + 22] = 3.;
    single[1 + 36] = 8.;
    let steep = 8.;
    let spare = (empty + loaded) / 2.;
    let about = 4.6 + 2. + spare;
    let a = steep / 6. * (-about / 12f64).exp();
    let h = &mut single[1 + JOINT_WIDTH..][..JOINT_WIDTH + 2];
    h[0] = gain;
    // The other jobs are worth about 5, so at the chosen moment the climb must be too.
    h[1] = -steep * (2. * (-about / 12f64).exp() - 1.) + 13. / gain;
    h[2 + 4] = a * (loaded - empty) / 2.;
    h[2 + 7] = steep;
    h[2 + 20] = a * 1.2;
    h[2 + 29] = a * 1.4;
    w[(KINDS + CLIMB) * WIDE + 1 + KINDS + 2] = -8.;
    w[(KINDS + CLIMB) * WIDE + 1 + KINDS + 20] = share;
    policy(w)
}
/// `hand=EMPTY/LOADED/SHARE/GAIN=FILE`
pub fn hand_side(name: &str) -> Option<Control> {
    let (s, file) = name.strip_prefix("hand=")?.split_once('=').expect("hand=E/L/S/G=FILE");
    let v: Vec<f64> = s.split('/').map(|x| x.parse().expect("number")).collect();
    Some(Control::Joint(hand_set(&joint_policy(file), v[0], v[1], v[2], v[3])))
}
fn save(out: &str, name: &str) {
    assert!(!fs::exists(out).unwrap(), "refusing to overwrite {out}");
    let Some(Control::Joint(p)) = hand_side(name) else { panic!("hand=...") };
    let file = name.rsplit('=').next().unwrap();
    let mut v: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    v["hand_set"] = json!({"warning": "NOT A TRAINED COACH. The two climb rows were written by hand as evidence that the policy can express a late climb. All else, this file's training record included, belongs to the source.",
        "source": file, "side": name, "command": std::env::args().collect::<Vec<_>>()});
    v["champions"] = json!([p]);
    fs::write(out, serde_json::to_vec(&v).unwrap()).unwrap();
    println!("{out}")
}
pub fn run(a: &[String], load: &dyn Fn(&str) -> Control) {
    let num = |k: usize| a[k].parse::<u32>().expect("number");
    match a.first().map(String::as_str) {
        Some("offers") => { fresh(&a[1], &dev(num(2), num(3))); offers(&a[1], num(2), num(3)) }
        Some(c @ ("finish" | "order-once")) => {
            fresh(&a[1], &dev(num(2), num(3)));
            finish(&a[1], num(2), num(3), &a[4..].iter().map(|x| x.parse().unwrap()).collect::<Vec<_>>(), c == "order-once")
        }
        Some("sweep") => sweep(&a[1], num(2), num(3), &a[4..], load),
        Some("explore") => { fresh(&a[1], &dev(num(2), num(4))); explore(&a[1], num(2), num(3), num(4), a[5].parse().unwrap()) }
        Some("hand-set") => save(&a[1], &a[2]),
        _ => println!("climb offers COACH SEED N | finish COACH SEED N T.. | order-once COACH SEED N T.. | sweep OUT SEED PAIRS A::B.. | explore COACH SEED DIRECTIONS FIXTURES SIGMA | hand-set OUT hand=E/L/S/G=FILE
sides: climber=PLAN=FILE (see Plan::parse) | hand=EMPTY/LOADED/SHARE/GAIN=FILE | any other side"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{coach::{Habits, handling}, field::own};
    /// An idle plan must leave the coach's matches as they are.
    #[test]
    fn a_plan_that_never_acts_changes_nothing() {
        let p = joint::founder(Habits { hold: 1., space: 1. });
        let (a, b) = (Control::Joint(p.clone()), Control::Climber(p, Plan::parse("k3,t-1")));
        for s in 73501..73503 {
            let (x, y) = (game(&a, &a, s, true), game(&b, &a, s, true));
            assert!(x.score() == y.score() && x.trace == y.trace)
        }
    }
    #[test]
    fn a_plan_gets_robots_up() {
        let p = joint::founder(Habits { hold: 1., space: 1. });
        let (a, b) = (Control::Joint(p.clone()), Control::Climber(p, Plan::parse("k3,t25")));
        let up: usize = (615_000..615_010).map(|s| game(&b, &a, s, false).bots[..3].iter().filter(|b| b.stage.is_some()).count()).sum();
        assert!(up >= 20, "{up} of 30")
    }
    /// Place of the handling time in the inputs, which `hand_set` relies on.
    #[test]
    fn hand_set_reads_the_climb_time() {
        let a = Control::Joint(joint::founder(Habits::default()));
        let mut w = World::new(draft(1).map(|k| &ROSTER[k]), [&a, &a], 1, false);
        while w.rem() > 30. { w.step() }
        let c = w.actors(0).into_iter().flat_map(|t| t.options).find(|c| c.act == CLIMB).unwrap();
        let (x, s) = (joint::single(&w, &c), &w.bots[c.by].rated);
        assert!((x[29] - ((handling(CLIMB, s) - 4.6) / 1.4).clamp(-1., 1.)).abs() < 1e-9 && own(0, c.p).x > 3.)
    }
}
