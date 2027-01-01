//! Hand-made rules laid over a joint coach, and where its robots' seconds go. `coach learn ... +rule=SPEC` trains a coach
//! inside such a rule and its file always plays with it. Everything else here is analysis only. `rule=SPEC=FILE.coach.json` takes comma-separated parts:
//! "b2/1.5" amplify only with so many loaded robots within so many seconds of the speaker (or with under 16 s left);
//! "B2/1.5" the same and press at once when that holds; "w6" a loaded robot at the speaker holds its note up to so many
//! seconds while the amp is charged once or twice but not running ("W6": only when charged twice);
//! "a" no amp note while charged twice or amplified; "e" no source trip or pick that cannot end in a score, park instead;
//! "d0.05" shoot from the quickest place whose chance is within so much of the best; "c7/2.5" climb with so many spare seconds,
//! empty and loaded; "z1" trap with a note with so many spare seconds; "g" the weakest robot is a full-time defender;
//! "p0/1/10" one robot only carries from the source and passes to landing 0, one stays home and finishes, until 10 s before the
//! end. The passer is the weakest shooter and driver (0), the fastest (1) or the shortest shooter (2);
//! "s3" press exactly when a loaded robot is at the speaker and so many notes, held there or loose in the wing, are ready;
//! "m" a loaded robot near home fills the amp first while it is neither charged nor running.
//! In "p", 3 makes both others passers.
//! "P0/3/20" is "p0/3/20" with two faults put right: a passer may take any loose note beyond its own side of midfield, where
//! the opponent's passes land included, and with "m" a passer on its way keeps its note for the pass;
//! "Y0/1" passes go to the one of these landings that is farther from every opponent;
//! "h" the alliance follows "P" (and "m") only while that looks better than the coach on its own, by a switch written by hand;
//! "L1/0/.." the same with other weights, `plan::INPUTS` of them (`plan.rs`);
//! "T" the shortest shooter camps near the opponent's landing and takes what lies in that wing. "U" follows the last landing.
use crate::{climb, coach::{handling, trip}, control::*, draft, field::*, joint::{Actor, Who}, plan, world::*};
use sim_core::V;
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap, fs};

#[derive(Clone, Debug, Default)]
pub struct Rules {
    press: Option<(usize, f64, bool)>,
    hold: Option<(f64, u32)>,
    amp: bool,
    end: bool,
    far: Option<f64>,
    climb: Option<climb::Plan>,
    trap: Option<f64>,
    guard: bool,
    stock: Option<f64>,
    first: bool,
    feed: Option<(usize, usize, f64)>,
    /// The corrected form of `feed`.
    fixed: bool,
    /// One robot steals passes: beside the usual landing, or (true) where the last pass came down.
    camp: Option<bool>,
    /// Landings to choose from.
    pub(crate) spots: Vec<usize>,
    /// Weights of the worth of feeding against cycling. None: always feed.
    pub(crate) score: Option<[f64; plan::INPUTS]>,
}
// When each robot began to hold and when it last did, by match clock. A match stays on one thread; a clock that ran back starts afresh.
thread_local! { static SINCE: RefCell<[(f64, f64); 6]> = const { RefCell::new([(-1., -1.); 6]) } }

impl Rules {
    pub fn parse(s: &str) -> Self {
        let mut r = Rules::default();
        for f in s.split(',') {
            let (k, v) = f.split_at(1);
            let n = || v.parse::<f64>().expect("number");
            let two = || v.split_once('/').map(|(a, b)| (a.parse::<f64>().unwrap(), b.parse::<f64>().unwrap())).expect("A/B");
            match k {
                "b" => r.press = Some((two().0 as usize, two().1, false)),
                "B" => r.press = Some((two().0 as usize, two().1, true)),
                "w" => r.hold = Some((n(), 1)),
                "W" => r.hold = Some((n(), 2)),
                "a" => r.amp = true,
                "e" => r.end = true,
                "d" => r.far = Some(n()),
                "c" => r.climb = Some(climb::Plan::parse(&format!("k3,s{v}"))),
                "z" => r.trap = Some(n()),
                "Y" => r.spots = v.split('/').map(|x| x.parse().unwrap()).collect(),
                "h" => r.score = Some(plan::HAND),
                "L" => r.score = Some(v.split('/').map(|x| x.parse().unwrap()).collect::<Vec<f64>>().try_into().expect("one weight per input")),
                "T" => r.camp = Some(false),
                "U" => r.camp = Some(true),
                "p" | "P" => { r.fixed = k == "P"; let v: Vec<f64> = v.split('/').map(|x| x.parse().unwrap()).collect(); r.feed = Some((v[0] as usize, v[1] as usize, v[2])) }
                "s" => r.stock = Some(n()),
                "m" => r.first = true,
                "g" => r.guard = true,
                _ => panic!("unknown rule {f}"),
            }
        }
        assert!(r.fixed || r.spots.is_empty() && r.score.is_none(), "Y, h and L need P");
        assert!(r.spots.iter().all(|k| *k < LANDINGS.len()));
        r
    }
    /// The landing of a plan that does not choose one.
    pub(crate) fn landing(&self) -> usize {
        self.feed.map_or(0, |f| f.0)
    }
    /// The robots that carry and pass, and the one that stays home and finishes.
    pub(crate) fn roles(&self, w: &World, side: usize) -> ([bool; 3], usize) {
        let Some((_, who, _)) = self.feed else { return ([false; 3], usize::MAX) };
        let team = side * 3..side * 3 + 3;
        let slow = |j: usize| if w.bots[j].rated.amp.1 > 0. { w.bots[j].rated.amp.0 } else { 9. };
        if who == 3 {
            let work = |j: usize| { let r = &w.bots[j].rated; slow(j) / 3. + r.aim + r.floor.0 + 4. / r.speed - 2. * r.near };
            let finisher = team.min_by(|&a, &b| work(a).total_cmp(&work(b))).unwrap();
            return ([0, 1, 2].map(|k| side * 3 + k != finisher), finisher)
        }
        let worst = |j: usize| match who { 0 => w.bots[j].rated.range + w.bots[j].rated.speed, 1 => -w.bots[j].rated.speed, _ => w.bots[j].rated.range };
        let passer = team.clone().min_by(|&a, &b| worst(a).total_cmp(&worst(b))).unwrap();
        ([0, 1, 2].map(|k| side * 3 + k == passer), team.filter(|&j| j != passer).min_by(|&a, &b| slow(a).total_cmp(&slow(b))).unwrap())
    }
    pub fn restrict(&self, w: &World, side: usize, team: &mut [Actor]) {
        if w.auto() { return }
        let (t, rem) = (w.t(), w.rem());
        let live = w.amplified(side, t);
        let shoot = own(side, NEAR[0]);
        let (passers, finisher) = self.roles(w, side);
        let ready = |d: f64| (side * 3..side * 3 + 3).filter(|&i| w.bots[i].note.is_some() && trip(&w.bots[i], NEAR_, shoot) <= d
            && !w.bots[i].job.is_some_and(|j| j.act == AMP_)).count();
        for a in team.iter_mut() {
            let keep = |a: &mut Actor, f: &dyn Fn(&crate::world::Cand) -> bool| {
                if !a.options.iter().any(f) { return }
                let first = a.options[0];
                a.options.retain(|c| f(c));
                a.now = a.now && (a.options[0].act, a.options[0].target) == (first.act, first.target)
            };
            let i = match a.who {
                Who::Button => {
                    if let Some(n) = self.stock {
                        let loose = w.notes.iter().filter(|n| matches!(n, Note::Floor(p) if own(side, *p).x < WING)).count();
                        let yes = (ready(2.) + loose) as f64 >= n && ready(1.2) > 0 || rem < 16.;
                        keep(a, &|c| c.act == if yes { BUTTON } else { HOLD });
                        continue;
                    }
                    if let Some((n, d, force)) = self.press {
                        let yes = ready(d) >= n || rem < 16.;
                        if !yes { keep(a, &|c| c.act == HOLD) } else if force { keep(a, &|c| c.act == BUTTON) }
                    }
                    continue;
                }
                Who::Spot => continue,
                Who::Robot(i) => i,
            };
            if a.options.len() < 2 { continue }
            let b = &w.bots[i];
            if let Some(follow) = self.camp && b.note.is_none() && rem > 20.
                && (side * 3..side * 3 + 3).min_by(|&a, &b| w.bots[a].rated.range.total_cmp(&w.bots[b].rated.range)) == Some(i) {
                let far = |c: &Cand| c.act == PICK && own(side, c.p).x > L - WING;
                if a.options.iter().any(far) { keep(a, &far) } else {
                    let last = w.stats.passes.iter().rev().find(|p| p.by / 3 != side && p.landed.is_some()).filter(|_| follow);
                    if let Some(p) = last && let Some(c) = a.options.iter_mut().find(|c| c.act == BLOCK && c.target == 2) {
                        c.p = fit(&maps()[b.s.tall as usize].field, p.aim)
                    }
                    keep(a, &|c| c.act == BLOCK && c.target == 2)
                }
                continue;
            }
            let x = own(side, b.b.p).x;
            // Under the other plan the coach is on its own.
            let feed = self.score.is_none() || w.plan[side].under[i % 3];
            let passer = feed && passers[i % 3] && self.feed.is_some_and(|f| rem > f.2);
            if self.first && feed && !(self.fixed && passer && x > 6.5) && b.note.is_some() && !live && w.bank[side] < 2 && b.rated.amp.1 > 0. && own(side, b.b.p).x < 9. && rem > 14.
                && !(side * 3..side * 3 + 3).any(|j| j != i && w.bank[side] == 1 && w.bots[j].note.is_some() && w.bots[j].job.is_some_and(|k| k.act == AMP_)) {
                keep(a, &|c| c.act == AMP_);
                continue;
            }
            if let Some((land, _, late)) = self.feed && feed && rem > late {
                let land = if self.spots.is_empty() { land } else { w.plan[side].spot };
                if passer && (x > 6.5 || b.note.is_none()) {
                    if b.note.is_some() { keep(a, &|c| c.act == PASS && c.target == land) }
                    else { keep(a, &|c| c.act == SOURCE || c.act == PICK && own(side, c.p).x > 7.5 && (self.fixed || own(side, c.p).x < 14.)) }
                    continue;
                }
                if i == finisher && b.note.is_none() {
                    let loose = |c: &Cand| c.act == PICK && own(side, c.p).x < 9.;
                    if a.options.iter().any(loose) { keep(a, &loose) } else { keep(a, &|c| c.act == MEET && c.target == land) }
                    continue;
                }
            }
            if self.guard && b.note.is_none() && rem > 22. {
                let m = Control::Manual(Style::Dedicated);
                let v: Vec<f64> = a.options.iter().map(|c| m.value(w, i, c)).collect();
                let n = (0..v.len()).max_by(|&x, &y| v[x].total_cmp(&v[y])).unwrap();
                if a.options.iter().zip(&v).any(|(c, v)| c.act == DEFEND && *v > 0.) {
                    let c = a.options[n];
                    a.now = a.now && n == 0;
                    a.options = vec![c];
                    continue;
                }
            }
            if let Some(s) = self.trap && b.note.is_some() && b.rated.trap > 0. && b.stage.is_none() {
                let best = a.options.iter().filter(|c| c.act == TRAP).map(|c| trip(b, TRAP, c.p)).fold(f64::INFINITY, f64::min);
                if rem <= best + b.rated.climb.0 + 3. + s && rem >= best + b.rated.climb.0 + 3.3 {
                    keep(a, &|c| c.act == TRAP && trip(b, TRAP, c.p) < best + 0.3);
                    continue;
                }
            }
            if self.amp && b.note.is_some() && (live || w.bank[side] >= 2) { keep(a, &|c| c.act != AMP_) }
            if let Some(slack) = self.far && b.note.is_some() {
                // The coach keeps its own view of when to shoot: only the place behind its near shot changes.
                let spots: Vec<Cand> = NEAR.iter().chain(&FAR).map(|&p| own(side, p))
                    .map(|p| w.cand(i, NEAR_, 0, p, V::ZERO, w.shot_p(i, p), b.s.aim)).collect();
                let top = spots.iter().map(|c| c.prob).fold(0., f64::max);
                let best = *spots.iter().filter(|c| c.prob >= top - slack).min_by(|x, y| trip(b, NEAR_, x.p).total_cmp(&trip(b, NEAR_, y.p))).unwrap();
                if a.options.iter().any(|c| c.act == NEAR_) {
                    let first = a.options[0].act;
                    a.options.retain(|c| c.act != NEAR_ && c.act != FAR_);
                    let shooting = a.now && first == NEAR_;
                    a.now = a.now && first != FAR_ ;
                    if shooting { a.options.insert(0, best) } else { a.options.push(best) }
                }
            }
            if let Some((most, need)) = self.hold && b.note.is_some() && !live && w.bank[side] >= need && rem > 14. && trip(b, NEAR_, shoot) < 1.0 {
                let first = SINCE.with(|s| {
                    let x = &mut s.borrow_mut()[i];
                    if x.1 > t || t - x.1 > 1.1 { x.0 = t }
                    x.1 = t;
                    x.0
                });
                if t - first < most { keep(a, &|c| c.act == AMP_ && w.bank[side] < 2 || c.act == WAIT && c.target == 0) }
            }
            if self.end && b.stage.is_none() {
                let done = |c: &Cand| {
                    let back = ride(b.rated.speed, b.rated.accel, c.p, shoot) + b.rated.aim;
                    match c.act {
                        SOURCE | PICK => trip(b, c.act, c.p) + handling(c.act, &b.rated) + back < rem,
                        NEAR_ | FAR_ | AMP_ => trip(b, c.act, c.p) + handling(c.act, &b.rated) < rem,
                        _ => true,
                    }
                };
                if !a.options.iter().any(|c| matches!(c.act, SOURCE | PICK | NEAR_ | FAR_ | AMP_) && done(c)) {
                    let near = a.options.iter().filter(|c| c.act == PARK).map(|c| trip(b, PARK, c.p)).fold(f64::INFINITY, f64::min);
                    let up = self.climb.is_some() && a.options.iter().any(|c| c.act == CLIMB && trip(b, CLIMB, c.p) + b.rated.climb.0 < rem + 0.3)
                        || b.job.is_some_and(|j| j.act == CLIMB);
                    keep(a, &|c| if up { c.act == CLIMB } else { c.act == PARK && trip(b, PARK, c.p) <= near + 0.01 })
                } else { keep(a, &done) }
            }
        }
        if let Some(p) = &self.climb { p.restrict(w, side, team) }
    }
}
/// `rule=SPEC=FILE` with FILE any joint coach, `hand=...` included.
pub fn side(name: &str) -> Option<Control> {
    let (spec, file) = name.strip_prefix("rule=")?.split_once('=').expect("rule=SPEC=FILE");
    Some(Control::Ruled(climb::joint_policy(file), Rules::parse(spec)))
}

type Sums = BTreeMap<String, f64>;
fn watch(red: &Control, blue: &Control, seed: u32, who: usize) -> Sums {
    let d = draft(seed);
    let mut w = World::new(d.map(|k| &crate::ROSTER[k]), [red, blue], seed, true);
    let mut m = Sums::new();
    let base = who * 3;
    let mut add = |k: String, v: f64| *m.entry(k).or_default() += v;
    let (mut before, mut bank, mut amp_end) = (w.stats.points[who], 0, w.amp_end[who]);
    let (mut full, mut window) = (None::<f64>, None::<(f64, u32)>);
    while w.tick < TICKS {
        let part = if w.auto() { "auto" } else if w.tick < AUTO + GAP { "gap" } else { "tele" };
        let held: Vec<bool> = w.bots[base..base + 3].iter().map(|b| b.note.is_some()).collect();
        let near = (base..base + 3).filter(|&i| held[i - base] && trip(&w.bots[i], NEAR_, own(who, NEAR[0])) < 2.).count();
        w.step();
        if part == "tele" && let Control::Ruled(_, Rules { score: Some(_), .. }) = [red, blue][who] {
            for (n, x) in plan::INPUT.iter().zip(plan::inputs(&w, who)) { add(format!("plan input, {n}"), x / 2700.) }
        }
        if part != "gap" {
            for (k, b) in w.bots[base..base + 3].iter().enumerate() {
                let loaded = b.note.is_some();
                let class = match b.job {
                    _ if b.stage.is_some() || b.down > 0. => "on chain",
                    None => "no job",
                    Some(j) => match j.act {
                        DEFEND | BLOCK => "defend",
                        WAIT | MEET | HOLD => if loaded { "wait loaded" } else { "wait empty" },
                        PARK => "park",
                        a if j.working => match a {
                            SOURCE => if j.left > 0. { "intake source" } else { "queue for feed" },
                            PICK => "intake floor",
                            NEAR_ | FAR_ => "aim and shoot",
                            AMP_ => "place in amp",
                            PASS => "aim pass",
                            _ => "climb",
                        },
                        _ => if b.b.vel.len() < 0.3 && b.b.p.dist(j.p) > 0.35 && w.t() - j.since > 0.4 { "stuck or blocked" }
                            else if loaded { "drive loaded" } else { "drive empty" },
                    },
                };
                add(format!("{part}: {class}"), DT);
                add(format!("slot {}: {class}", k + 1), if part == "tele" { DT } else { 0. });
            }
        }
        let now = w.stats.points[who];
        let gain = |c: usize| now[c] - before[c];
        if part == "tele" {
            let n = gain(3);
            if n > 0. { add(format!("amp notes, {}", if w.amplified(who, w.t()) { "while amplified" } else if bank >= 2 { "already charged twice" } else { "charging" }), n) }
            let n = gain(4) / 2.;
            if n > 0. { add(format!("plain speaker, {}", if w.amplified(who, w.t()) || window.is_some() { "window used up" } else { ["bank 0", "bank 1", "bank 2"][bank as usize] }), n) }
        }
        before = now;
        if w.bank[who] == 2 && bank < 2 { full = Some(w.t()) }
        bank = w.bank[who];
        if w.amp_end[who] != amp_end {
            amp_end = w.amp_end[who];
            window = Some((amp_end, 4));
            add("windows".into(), 1.);
            add(format!("windows pressed with {near} ready"), 1.);
            add("seconds from charged to press".into(), full.take().map_or(0., |f| w.t() - f));
        }
        if let Some((end, left)) = &mut window {
            *left = w.amp_left[who];
            if w.t() > *end + 1. || *left == 0 {
                add(format!("windows with {} notes", 4 - *left), 1.);
                window = None
            }
        }
    }
    if let Some((_, left)) = window { add(format!("windows with {} notes", 4 - left), 1.) }
    add("seconds of feeding".into(), w.plan[who].feeding);
    add("changes of plan".into(), w.plan[who].switches as f64);
    if bank == 2 { add("charged at the end, unused".into(), 1.) }
    if bank == 1 { add("one amp note at the end, unused".into(), 1.) }
    for b in &w.bots[base..base + 3] { add("notes held at the end".into(), b.note.is_some() as u8 as f64) }
    // Trips, from the trace: ordered, then done, failed, or replaced.
    let log = w.trace.take().unwrap();
    for i in base..base + 3 {
        let mut job: Option<(f64, String, f64)> = None;
        let mut last = 18.;
        for (t, j, s) in log.iter().filter(|(_, j, _)| *j == i) {
            debug_assert_eq!(*j, i);
            if s.starts_with("**") || s.starts_with("!!") || s.starts_with("##") { continue }
            let word: Vec<&str> = s.split_whitespace().collect();
            let tele = *t > 18.;
            if let Some(end) = s.strip_prefix("  ") {
                if let Some((t0, name, eta)) = job.take() && tele {
                    let ok = end.ends_with("ok");
                    add(format!("trips {name}: {}", if ok { "done" } else { "failed" }), 1.);
                    add(format!("seconds {name}: {}", if ok { "done" } else { "failed" }), t - t0);
                    if ok { add(format!("longer than rated, {name}"), t - t0 - eta) }
                }
                if tele && ["near", "far", "amp"].contains(&word[0]) {
                    add("releases".into(), 1.);
                    add("seconds between releases".into(), t - last);
                    last = *t
                }
            } else {
                if let Some((t0, name, _)) = job.take() && tele {
                    add(format!("trips {name}: cancelled"), 1.);
                    add(format!("seconds {name}: cancelled"), t - t0.max(18.))
                }
                let eta = s.rsplit("eta=").next().unwrap().parse().unwrap_or(0.);
                job = Some((*t, word[0].into(), eta))
            }
        }
        add("seconds after the last release".into(), TICKS as f64 * DT - last);
    }
    m
}
/// trial seconds OUT.json SEED PAIRS A:B : per match of A, over both seats, with a standard error.
pub fn seconds(out: &str, first: u32, n: u32, pairs: &[String], load: &dyn Fn(&str) -> Control) {
    assert!(first + n < 900_000);
    let mut all = serde_json::Map::new();
    for p in pairs {
        let (a, b) = p.split_once("::").expect("A::B");
        let (x, y) = (load(a), load(b));
        let r: Vec<Sums> = (0..2 * n).into_par_iter().map(|k| if k % 2 == 0 { watch(&x, &y, first + k / 2, 0) } else { watch(&y, &x, first + k / 2, 1) }).collect();
        let mut sum = Sums::new();
        for m in &r { for (k, v) in m { *sum.entry(k.clone()).or_default() += v / r.len() as f64 } }
        all.insert(p.clone(), json!(sum));
    }
    fs::write(out, serde_json::to_string_pretty(&Value::from(all)).unwrap()).unwrap()
}
/// trial rules OUT.json SEED PAIRS A::B ... : margin of A, colour-swapped, and the points of both.
pub fn rules(out: &str, first: u32, n: u32, rows: &[String], load: &dyn Fn(&str) -> Control) {
    assert!(first + n < 900_000 && !fs::exists(out).unwrap());
    let r: Vec<Value> = rows.iter().map(|l| {
        let (a, b) = l.split_once("::").expect("A::B");
        let v = climb::row(l, &climb::duel(&load(a), &load(b), &(first..first + n)));
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        v
    }).collect();
    fs::write(out, serde_json::to_string(&json!({"first_seed": first, "pairs": n, "physics": physics(), "rows": r})).unwrap()).unwrap()
}

// ---- Can the coach's own weights express it? A short search over ten added weights, with the margin as its only reward.

const ADDED: usize = 10;
/// (row, input or bias, sign) of each added weight, in the joint layout.
fn added() -> [Vec<(usize, Option<usize>, f64)>; ADDED] {
    let (away, place, bank, run, wing, flying) = (20, 2, 8, 40, 13, crate::joint::FLYING);
    [
        vec![(PASS, None, 1.)],
        vec![(PASS, Some(away), 1.)],
        // Towards the own wing.
        vec![(PASS, Some(place), -1.)],
        vec![(SOURCE, Some(away), 1.)],
        vec![(PICK, Some(away), -1.)],
        vec![(PICK, Some(flying), 1.)],
        // Wait at home where notes land.
        vec![(MEET, None, 1.), (MEET, Some(away), -1.), (MEET, Some(place), -1.)],
        // Fill the amp while it is neither charged nor running.
        vec![(AMP_, Some(bank), -1.)],
        vec![(AMP_, Some(run), -1.)],
        vec![(SOURCE, Some(wing), -1.)],
    ]
}
fn with_added(p: &sim_core::discovery::Policy, v: &[f64]) -> sim_core::discovery::Policy {
    let width = 3 * crate::joint::JOINT_WIDTH + 5;
    let mut w = p.weights().to_vec();
    for (l, v) in added().iter().zip(v) {
        for (row, input, sign) in l {
            let k = row * width + input.map_or(0, |i| 1 + i);
            w[k] = (w[k] + sign * v).clamp(-8., 8.)
        }
    }
    climb::policy(w)
}
/// `added=V/V/...=FILE`
pub fn added_side(name: &str) -> Option<Control> {
    let (v, file) = name.strip_prefix("added=")?.split_once('=').expect("added=V/..=FILE");
    let v: Vec<f64> = v.split('/').map(|x| x.parse().unwrap()).collect();
    assert_eq!(v.len(), ADDED);
    Some(Control::Joint(with_added(&climb::joint_policy(file), &v)))
}
/// Cross-entropy search. `trial tune STATE.json FILE FIRST_SEED GENERATIONS POPULATION FIXTURES`. Run again to go on.
pub fn tune(state: &str, file: &str, first: u32, gens: usize, pop: usize, fixtures: u32) {
    let p = climb::joint_policy(file);
    let home = Control::Joint(p.clone());
    let mut s: Value = fs::read_to_string(state).map_or(json!({"file": file, "calls": 0, "mean": [6., 3., 3., 2., 1., 1., 2., 1., 1., 0.],
        "sd": [3., 2., 2., 2., 1., 1., 2., 1., 1., 1.], "log": []}), |t| serde_json::from_str(&t).unwrap());
    let read = |v: &Value| -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() };
    for _ in 0..gens {
        let (mean, sd, calls) = (read(&s["mean"]), read(&s["sd"]), s["calls"].as_u64().unwrap() as u32);
        assert!(calls + pop as u32 * fixtures <= 2000, "budget");
        let g = calls / (pop as u32 * fixtures);
        let mut r = sim_core::Random(7919 * (g + 1));
        let mut normal = || (0..12).map(|_| r.draw()).sum::<f64>() - 6.;
        let all: Vec<Vec<f64>> = (0..pop).map(|k| mean.iter().zip(&sd).map(|(m, s)| if k == 0 { *m } else { (m + s * normal()).clamp(-8., 12.) }).collect()).collect();
        let sides: Vec<Control> = all.iter().map(|v| Control::Joint(with_added(&p, v))).collect();
        let marks: Vec<f64> = (0..pop * fixtures as usize).into_par_iter()
            .map(|k| crate::play::pair(&sides[k / fixtures as usize], &home, first + g * fixtures + k as u32 % fixtures)).collect();
        let mut rank: Vec<(f64, usize)> = marks.chunks(fixtures as usize).map(|c| c.iter().sum::<f64>() / fixtures as f64).enumerate().map(|(k, m)| (m, k)).collect();
        println!("gen {g}: centre {:+.1}, best {:+.1}", rank[0].0, rank.iter().map(|x| x.0).fold(f64::MIN, f64::max));
        rank.sort_by(|a, b| b.0.total_cmp(&a.0));
        let top = &rank[..pop / 4];
        let m: Vec<f64> = (0..ADDED).map(|d| top.iter().map(|x| all[x.1][d]).sum::<f64>() / top.len() as f64).collect();
        let d: Vec<f64> = (0..ADDED).map(|d| (top.iter().map(|x| (all[x.1][d] - m[d]).powi(2)).sum::<f64>() / top.len() as f64).sqrt() + 0.25).collect();
        s["log"].as_array_mut().unwrap().push(json!({"gen": g, "centre": mean, "top": top[0].0}));
        (s["mean"], s["sd"], s["calls"]) = (json!(m), json!(d), json!(calls + pop as u32 * fixtures));
        fs::write(state, serde_json::to_string(&s).unwrap()).unwrap()
    }
    println!("added={}", read(&s["mean"]).iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::v;
    #[test]
    fn a_rule_that_never_acts_changes_nothing() {
        let p = crate::joint::founder(crate::coach::Habits { hold: 1., space: 1. });
        let (a, b) = (Control::Joint(p.clone()), Control::Ruled(p, Rules::parse("p0/3/999")));
        for s in [617_900, 617_901] { assert_eq!(crate::play::game(&a, &a, s, false).score(), crate::play::game(&b, &a, s, false).score()) }
    }
    fn coach(spec: &str) -> Control {
        side(&format!("rule={spec}={}/../../policies/warm/joint/s41.coach.json", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }
    /// The camper takes far more passes than an ordinary opponent, one that follows the landing included.
    #[test]
    fn a_camper_steals_passes() {
        let feed = coach("P0/3/20,m");
        let stolen = |spec: &str| {
            let foe = coach(spec);
            (611_000..611_003).map(|s| crate::play::game(&feed, &foe, s, false).stats.theft[1]).sum::<u32>()
        };
        let plain = stolen("p0/3/999");
        for spec in ["T", "U"] { let n = stolen(spec); assert!(n > plain + 6, "{spec}: {n} against {plain}") }
    }
    /// A loaded passer at x 8 with an empty amp: the old rule sends it to the amp, the corrected one lets it pass.
    /// An empty one may take a note where the opponent's passes land only under the corrected rule.
    #[test]
    fn the_corrected_plan_keeps_passers_passing() {
        for (spec, load, loot) in [("p0/3/20,m", AMP_, false), ("P0/3/20,m", PASS, true)] {
            let c = coach(spec);
            let Control::Ruled(_, r) = &c else { panic!() };
            let d = draft(611_005);
            let mut w = World::new(d.map(|k| &crate::ROSTER[k]), [&c, &c], 611_005, false);
            while w.tick < AUTO + GAP { w.step() }
            let (passers, _) = r.roles(&w, 0);
            let i = (0..3).find(|&i| passers[i] && w.bots[i].rated.amp.1 > 0.).unwrap();
            for b in &mut w.bots { b.job = None; if let Some(n) = b.note.take() { w.notes[n] = Note::Lost } }
            w.bank = [0; 2];
            w.bots[i].b.p = v(8., 4.);
            let kinds = |w: &World| { let mut t = w.actors(0); r.restrict(w, 0, &mut t); t.into_iter().find(|a| a.who == Who::Robot(i)).unwrap().options };
            w.notes[0] = Note::Floor(v(14.3, 6.3));
            assert_eq!(kinds(&w).iter().any(|c| c.act == PICK && c.target == 0), loot, "{spec}");
            w.notes[0] = Note::Held(i);
            w.bots[i].note = Some(0);
            assert!(kinds(&w).iter().all(|c| c.act == load), "{spec}")
        }
    }
}
