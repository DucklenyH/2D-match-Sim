//! Protected lineages for outcome-only policy search.
//!
//! Each lineage hill-climbs against its own elite, so being weaker than the
//! champion never costs it a turn while it is protected. Lineages meet only at
//! reviews. The only signal is the match margin: no labels, no shaping.
use super::Policy;
use crate::Random;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    sync::atomic::{AtomicUsize, Ordering},
};

/// All costs are in evaluations: one call of the margin callback, which is two
/// matches when it plays both colours.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Config {
    /// Exact number of callback calls. Must be even.
    pub evaluations: usize,
    /// Lineages developed side by side.
    pub lineages: usize,
    /// Development rounds a lineage receives before it can be retired.
    pub protected_rounds: usize,
    /// Rounds per lineage between cross-lineage reviews.
    pub review_every: usize,
    /// Reviews a mature lineage may survive only because it is still improving.
    pub extensions: usize,
    /// Mutants per development round.
    pub children: usize,
    /// Fixtures for every mutant, then again for the survivors.
    pub screen_pairs: usize,
    pub survivors: usize,
    /// Fresh paired fixtures: best mutant against its own lineage's elite.
    pub confirm_pairs: usize,
    /// Common fixtures on which lineages are compared.
    pub review_pairs: usize,
    /// Fresh paired fixtures: challenger against champion.
    pub promote_pairs: usize,
    /// Mean gain must exceed this many standard errors.
    pub confirm_z: f64,
    pub promote_z: f64,
}

impl Config {
    /// Calls made by `evolve(_, _, generations, population, pairs, _)`.
    pub fn baseline_evaluations(generations: usize, population: usize, pairs: usize) -> usize {
        generations * pairs * (population + 4)
    }

    /// Default settings with exactly the budget of that `evolve` call.
    pub fn matching(generations: usize, population: usize, pairs: usize) -> Self {
        Self::for_budget(Self::baseline_evaluations(generations, population, pairs))
    }

    /// Defaults scaled so protection covers about a quarter of a lineage's turns.
    pub fn for_budget(evaluations: usize) -> Self {
        let mut c = Self {
            evaluations,
            lineages: match evaluations {
                0..8_000 => 3,
                8_000..20_000 => 4,
                _ => 5,
            },
            protected_rounds: 0,
            review_every: 6,
            extensions: 2,
            children: 12,
            screen_pairs: 4,
            survivors: 4,
            confirm_pairs: 12,
            review_pairs: 16,
            promote_pairs: 32,
            confirm_z: 1.,
            promote_z: 1.28,
        };
        let turns = evaluations * 85 / 100 / (c.lineages * c.round_cost());
        c.protected_rounds = (turns / 4).div_ceil(c.review_every).max(1) * c.review_every;
        c
    }

    fn round_cost(&self) -> usize {
        (self.children + self.survivors) * self.screen_pairs + 2 * self.confirm_pairs
    }
    /// Upper bound: every elite and its previous snapshot, the champion, a promotion.
    fn review_cost(&self) -> usize {
        (2 * self.lineages + 1) * self.review_pairs + 2 * self.promote_pairs
    }
    /// Champion, two earlier champions and every elite, then one confirmation.
    fn final_cost(&self) -> usize {
        (self.lineages + 3) * self.review_pairs + 2 * self.promote_pairs
    }
    /// Enough for a lineage born now to receive all its protected rounds.
    fn protection_cost(&self) -> usize {
        self.protected_rounds * self.lineages * self.round_cost()
            + (self.protected_rounds / self.review_every + 1) * self.review_cost()
    }
    pub fn minimum_evaluations(&self) -> usize {
        self.final_cost() + self.protection_cost() + self.lineages * self.round_cost()
    }

    pub fn validate(&self) -> Result<(), String> {
        let even = [
            self.evaluations,
            self.screen_pairs,
            self.confirm_pairs,
            self.review_pairs,
            self.promote_pairs,
        ];
        if even.iter().any(|n| *n == 0 || n % 2 != 0) {
            return Err("evaluations and all pair counts must be even and positive".into());
        }
        if self.lineages == 0 || self.review_every == 0 {
            return Err("lineages and review_every must be positive".into());
        }
        if self.survivors == 0 || self.children < self.survivors {
            return Err("need 1 <= survivors <= children".into());
        }
        if self.promote_pairs < 8 {
            return Err("promotion checks each opponent group, so promote_pairs >= 8".into());
        }
        if ![self.confirm_z, self.promote_z]
            .iter()
            .all(|z| z.is_finite() && *z >= 0.)
        {
            return Err("z thresholds must be finite and non-negative".into());
        }
        let need = self.minimum_evaluations();
        if self.evaluations < need {
            return Err(format!(
                "{} evaluations cannot protect every first lineage; need {need}",
                self.evaluations
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Origin {
    /// The policy passed in.
    Initial,
    /// Random weights, chosen for unusual preferences.
    Fresh,
    /// A historical policy after several bold mutations.
    Fork,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Retirement {
    /// Same results or same preferences as a better lineage.
    Duplicate,
    /// Mature, no longer improving fast enough and clearly behind.
    Behind,
}

/// Mutation operators. The first four are those of `evolve`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Operator {
    AllRows,
    SomeRows,
    OneRow,
    OneWeight,
    /// Opposite change to the same few inputs of two actions.
    Contrast,
    /// One learned condition that favours one action over another.
    Switch,
    /// One input, every action.
    Column,
    /// A whole action row from an ancestor, or from outside once mature.
    Graft,
    /// Repeat or partly undo the last accepted step.
    Momentum,
}
use Operator::*;
const OPERATORS: [Operator; 9] = [
    AllRows, SomeRows, OneRow, OneWeight, Contrast, Switch, Column, Graft, Momentum,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OperatorCount {
    pub operator: Operator,
    pub tried: usize,
    /// Won its screen and went to fresh confirmation.
    pub finalist: usize,
    pub accepted: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LineageRecord {
    pub id: usize,
    pub origin: Origin,
    /// Evaluations already spent when it was born or retired.
    pub born_at: usize,
    pub retired_at: Option<usize>,
    pub retirement: Option<Retirement>,
    pub rounds: usize,
    pub accepted: usize,
    pub extensions_used: usize,
    /// Times one of its elites became champion.
    pub promotions: usize,
    pub step_size: f64,
    pub operators: Vec<OperatorCount>,
    pub founder: Policy,
    pub elite: Policy,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Standing {
    pub lineage: usize,
    pub rounds: usize,
    pub protected: bool,
    /// Mean margin on this review's common fixtures.
    pub margin: f64,
    /// Paired: this elite minus the champion that entered the review.
    pub versus_champion: f64,
    pub versus_champion_se: f64,
    /// Paired: this elite minus the same lineage at its previous review or birth.
    pub progress: f64,
    pub progress_se: f64,
    /// Share of action orderings that differ from the champion on fixed random
    /// inputs. A proxy: real observations are not random.
    pub preference_distance: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Challenge {
    pub lineage: Option<usize>,
    pub gain: f64,
    pub se: f64,
    /// Paired gain by opponent: champion, peers, history, history again.
    pub by_opponent: [f64; 4],
    pub accepted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Review {
    pub at: usize,
    pub standings: Vec<Standing>,
    pub challenge: Option<Challenge>,
    pub extended: Vec<usize>,
    pub retired: Option<usize>,
    pub born: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Spending {
    pub screen: usize,
    pub confirm: usize,
    pub review: usize,
    pub promote: usize,
    pub finish: usize,
}
impl Spending {
    pub fn total(&self) -> usize {
        self.screen + self.confirm + self.review + self.promote + self.finish
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub seed: u32,
    pub config: Config,
    pub spending: Spending,
    pub reviews: Vec<Review>,
    pub final_challenge: Challenge,
    /// Lineage of the final champion; `None` for a restored earlier champion.
    pub champion_lineage: Option<usize>,
    /// Every lineage that ever lived, with its founder and last elite.
    pub lineages: Vec<LineageRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Incubation {
    /// Founder, the champion after each review, then the final champion. Same
    /// shape as the result of `evolve`, so existing loaders accept it.
    pub champions: Vec<Policy>,
    pub report: Report,
}

/// Check the callback before a long run. Costs 5 calls per seed, outside any budget.
pub fn check_callback<F>(a: &Policy, b: &Policy, seeds: &[u32], evaluate: F) -> Result<(), String>
where
    F: Fn(&Policy, &Policy, u32) -> f64 + Sync,
{
    for &s in seeds {
        let (ab, again, ba) = (evaluate(a, b, s), evaluate(a, b, s), evaluate(b, a, s));
        let own = [evaluate(a, a, s), evaluate(b, b, s)];
        if ![ab, ba, own[0], own[1]].iter().all(|m| m.is_finite()) {
            return Err(format!("seed {s}: margin is not finite"));
        }
        if ab != again {
            return Err(format!("seed {s}: not deterministic ({ab} then {again})"));
        }
        if (ab + ba).abs() > 1e-9 || own.iter().any(|m| m.abs() > 1e-9) {
            return Err(format!(
                "seed {s}: not colour balanced (a-b {ab}, b-a {ba}, self {own:?})"
            ));
        }
    }
    Ok(())
}

fn mean_se(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    (
        mean,
        (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n * (n - 1.))).sqrt(),
    )
}
fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
fn minus(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}
fn noise(r: &mut Random) -> f64 {
    (r.draw() + r.draw() + r.draw() - 1.5) * 2.
}
/// Independent streams, so one lineage's draws never shift another's.
fn stream(seed: u32, tag: u32) -> Random {
    let mut r = Random(seed ^ tag.wrapping_mul(0x9e37_79b9).rotate_left(13));
    r.draw();
    r.draw();
    let hi = (r.draw() * 65536.) as u32;
    let lo = (r.draw() * 65536.) as u32;
    Random(hi << 16 | lo)
}

impl Policy {
    fn width(&self) -> usize {
        3 * self.features + 5
    }
    fn two_actions(&self, r: &mut Random) -> (usize, usize) {
        let a = r.index(self.actions);
        (
            a,
            (a + 1 + r.index((self.actions - 1).max(1))) % self.actions,
        )
    }
    fn nudge(&mut self, action: usize, input: usize, by: f64) {
        let i = action * self.width() + input;
        self.weights[i] = (self.weights[i] + by).clamp(-8., 8.);
    }

    fn contrast(&mut self, r: &mut Random, scale: f64) {
        let (a, b) = self.two_actions(r);
        for _ in 0..1 + r.index(3) {
            let (j, d) = (r.index(self.features + 1), scale * noise(r));
            self.nudge(a, j, d);
            if a != b {
                self.nudge(b, j, -d);
            }
        }
    }

    /// Write one gate into the least used hinge of two actions, opposite gains.
    /// The gate is either new or copied from an existing hinge of the first.
    fn switch(&mut self, r: &mut Random, scale: f64) {
        let (a, b) = self.two_actions(r);
        let (f, width) = (self.features, self.width());
        let at = |action: usize, h: usize| action * width + 1 + f + h * (f + 2);
        let weaker = |p: &Self, action: usize| {
            let g = |h| p.weights[at(action, h)].abs();
            if g(1) < g(0) { 1 } else { 0 }
        };
        let used = 1 - weaker(self, a);
        let reuse = self.weights[at(a, used)] != 0. && r.draw() < 0.4;
        let mut gate = vec![0.; f + 1];
        if reuse {
            gate.copy_from_slice(&self.weights[at(a, used) + 1..at(a, used) + f + 2]);
        } else {
            gate[0] = 0.6 * noise(r);
            for _ in 0..1 + r.index(3) {
                gate[1 + r.index(f)] = if r.draw() < 0.5 { -1. } else { 1. } * (0.5 + r.draw());
            }
        }
        let gain = 2. * scale * noise(r);
        let write = |p: &mut Self, action: usize, gain: f64| {
            let i = at(action, weaker(p, action));
            p.weights[i] = gain.clamp(-8., 8.);
            p.weights[i + 1..i + f + 2].copy_from_slice(&gate);
        };
        write(self, a, gain);
        if a != b {
            write(self, b, -gain);
        }
    }

    fn column(&mut self, r: &mut Random, scale: f64) {
        let j = r.index(self.features + 1);
        for a in 0..self.actions {
            self.nudge(a, j, scale * noise(r));
        }
    }

    fn graft(&mut self, r: &mut Random, donor: &Policy) {
        let (w, a) = (self.width(), r.index(self.actions));
        self.weights[a * w..(a + 1) * w].copy_from_slice(&donor.weights[a * w..(a + 1) * w]);
    }

    fn step(&mut self, by: &[f64], scale: f64) {
        for (w, d) in self.weights.iter_mut().zip(by) {
            *w = (*w + scale * d).clamp(-8., 8.);
        }
    }

    fn fresh(actions: usize, features: usize, r: &mut Random) -> Self {
        let mut p = Policy::new(actions, features);
        for a in 0..actions {
            p.nudge(a, 0, 1.2 * noise(r));
            for _ in 0..3 {
                p.nudge(a, 1 + r.index(features), 1.2 * noise(r));
            }
        }
        p.switch(r, 1.);
        p
    }

    fn fork(&self, r: &mut Random) -> Self {
        let mut p = self.clone();
        for _ in 0..2 + r.index(3) {
            match r.index(3) {
                0 => p.contrast(r, 1.7),
                1 => p.switch(r, 1.7),
                _ => p = p.perturb(r, 1.7, 2),
            }
        }
        p
    }
}

/// Fixed random inputs on which policies' action orderings are compared.
struct Probe(Vec<Vec<Vec<f64>>>);
impl Probe {
    fn new(seed: u32, actions: usize, features: usize) -> Self {
        let mut r = stream(seed, 0x5052);
        let mut x = |n: usize| (0..n).map(|_| 2. * r.draw() - 1.).collect::<Vec<f64>>();
        // Alternate features describe the shared state, the rest the candidate.
        Self(
            (0..64)
                .map(|k| {
                    let shared = x(features);
                    let row = |mut own: Vec<f64>| {
                        (k % 2..features)
                            .step_by(2)
                            .for_each(|j| own[j] = shared[j]);
                        own
                    };
                    (0..actions).map(|_| row(x(features))).collect()
                })
                .collect(),
        )
    }
    fn signature(&self, p: &Policy) -> Vec<i8> {
        let mut out = Vec::new();
        for state in &self.0 {
            let s: Vec<f64> = state
                .iter()
                .enumerate()
                .map(|(a, x)| p.score(a, x))
                .collect();
            for a in 0..s.len() {
                for b in 0..a {
                    out.push(s[a].partial_cmp(&s[b]).unwrap() as i8);
                }
            }
        }
        out
    }
    fn distance(a: &[i8], b: &[i8]) -> f64 {
        let d: u32 = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y) as u32).sum();
        d as f64 / (2 * a.len().max(1)) as f64
    }
}

struct Lineage {
    record: LineageRecord,
    rng: Random,
    /// Founder and every accepted elite.
    trail: Vec<Policy>,
    /// Elite at the previous review.
    snapshot: Policy,
    momentum: Option<Vec<f64>>,
    proposals: usize,
}
impl Lineage {
    fn elite(&self) -> &Policy {
        &self.record.elite
    }
    fn protected(&self, c: &Config) -> bool {
        self.record.rounds < c.protected_rounds
    }
}

struct Fixture {
    group: usize,
    rival: Policy,
    seed: u32,
}

struct Search<'a, F> {
    c: &'a Config,
    seed: u32,
    evaluate: &'a F,
    calls: AtomicUsize,
    spent: Spending,
    rng: Random,
    used: HashSet<u32>,
    probe: Probe,
    active: Vec<Lineage>,
    retired: Vec<LineageRecord>,
    /// Distinct past and present champions plus retired elites.
    hall: Vec<Policy>,
    champions: Vec<Policy>,
    champion_lineage: Option<usize>,
    founders: Vec<Vec<i8>>,
}

/// Which opponents a panel's four groups contain.
#[derive(Clone, Copy)]
enum Panel {
    /// Champion, peers, history, own ancestors.
    Develop(usize),
    /// Champion, peers, history, history.
    Common,
}

impl<F: Fn(&Policy, &Policy, u32) -> f64 + Sync> Search<'_, F> {
    fn left(&self) -> usize {
        self.c.evaluations - self.spent.total()
    }
    fn champion(&self) -> &Policy {
        self.champions.last().unwrap()
    }

    /// Seeds never repeat within a run, so every panel is fresh.
    fn fixtures(&mut self, n: usize, panel: Panel) -> Vec<Fixture> {
        (0..n)
            .map(|k| {
                let group = k % 4;
                let own = match panel {
                    Panel::Develop(i) => Some(i),
                    Panel::Common => None,
                };
                let r = &mut self.rng;
                let history = |r: &mut Random| self.hall[r.index(self.hall.len())].clone();
                let rival = match (group, own) {
                    (0, _) => self.champions.last().unwrap().clone(),
                    (1, _) => {
                        let peers: Vec<_> =
                            (0..self.active.len()).filter(|i| Some(*i) != own).collect();
                        if peers.is_empty() {
                            history(r)
                        } else {
                            self.active[peers[r.index(peers.len())]].elite().clone()
                        }
                    }
                    (3, Some(i)) => {
                        let trail = &self.active[i].trail;
                        trail[r.index(trail.len())].clone()
                    }
                    _ => history(r),
                };
                let seed = loop {
                    r.draw();
                    let s = r.0 & 0x7fff_ffff;
                    if self.used.insert(s) {
                        break s;
                    }
                };
                Fixture { group, rival, seed }
            })
            .collect()
    }

    /// Margins of every policy on the same fixtures. Order is fixed, so results
    /// do not depend on the number of threads.
    fn play(&self, policies: &[&Policy], fixtures: &[Fixture]) -> Vec<Vec<f64>> {
        let n = fixtures.len();
        let flat: Vec<f64> = (0..policies.len() * n)
            .into_par_iter()
            .map(|k| {
                let f = &fixtures[k % n];
                self.calls.fetch_add(1, Ordering::Relaxed);
                let m = (self.evaluate)(policies[k / n], &f.rival, f.seed);
                assert!(m.is_finite(), "margin must be finite");
                m
            })
            .collect();
        flat.chunks(n).map(<[f64]>::to_vec).collect()
    }

    fn spawn(&mut self, origin: Origin, initial: Option<Policy>) -> usize {
        let id = self.retired.len() + self.active.len();
        let mut rng = stream(self.seed, 1000 + id as u32);
        let (actions, features) = (self.champion().actions, self.champion().features);
        let founder = initial.unwrap_or_else(|| {
            let parent = if rng.draw() < 0.5 {
                self.champion().clone()
            } else {
                self.hall[rng.index(self.hall.len())].clone()
            };
            let mut known = self.founders.clone();
            known.extend(self.active.iter().map(|l| self.probe.signature(l.elite())));
            let novelty = |p: &Policy| {
                let s = self.probe.signature(p);
                known
                    .iter()
                    .map(|k| Probe::distance(&s, k))
                    .fold(f64::INFINITY, f64::min)
            };
            // Costs no matches. Strength is deliberately not looked at.
            (0..32)
                .map(|_| match origin {
                    Origin::Fork => parent.fork(&mut rng),
                    // Starting weights given to the first founder also reach later ones. Zero adds nothing.
                    _ => {
                        let mut p = Policy::fresh(actions, features, &mut rng);
                        for (w, start) in p.weights.iter_mut().zip(&self.champions[0].weights) {
                            *w = (*w + start).clamp(-8., 8.)
                        }
                        p
                    }
                })
                .map(|p| (novelty(&p), p))
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap()
                .1
        });
        self.founders.push(self.probe.signature(&founder));
        self.active.push(Lineage {
            rng,
            trail: vec![founder.clone()],
            snapshot: founder.clone(),
            momentum: None,
            proposals: 0,
            record: LineageRecord {
                id,
                origin,
                born_at: self.spent.total(),
                retired_at: None,
                retirement: None,
                rounds: 0,
                accepted: 0,
                extensions_used: 0,
                promotions: 0,
                step_size: 1.,
                operators: OPERATORS
                    .map(|operator| OperatorCount {
                        operator,
                        tried: 0,
                        finalist: 0,
                        accepted: 0,
                    })
                    .to_vec(),
                elite: founder.clone(),
                founder,
            },
        });
        id
    }

    fn mutate(&mut self, i: usize) -> (usize, Policy) {
        // Protected lineages take genes only from their own past.
        let donors: Vec<Policy> = if self.active[i].protected(self.c) {
            self.active[i].trail.clone()
        } else {
            let others = self.active.iter().enumerate().filter(|(j, _)| *j != i);
            others
                .map(|(_, l)| l.elite().clone())
                .chain(self.hall.iter().cloned())
                .collect()
        };
        let l = &mut self.active[i];
        let mut k = l.proposals % OPERATORS.len();
        l.proposals += 1;
        let r = &mut l.rng;
        let size = l.record.step_size * [0.15, 0.4, 0.9, 1.7][r.index(4)];
        let mut p = l.record.elite.clone();
        match OPERATORS[k] {
            AllRows => p = p.perturb(r, size, 0),
            SomeRows => p = p.perturb(r, size, 1),
            OneRow => p = p.perturb(r, size, 2),
            OneWeight => p = p.perturb(r, size, 3),
            Contrast => p.contrast(r, size),
            Switch => p.switch(r, size),
            Column => p.column(r, size),
            Graft => {
                let donor = &donors[r.index(donors.len())];
                p.graft(r, donor);
            }
            Momentum => match &l.momentum {
                Some(d) => p.step(d, [-0.5, 0.5, 1., 2.][r.index(4)]),
                None => {
                    k = OPERATORS.iter().position(|o| *o == Switch).unwrap();
                    p.switch(r, size)
                }
            },
        }
        // A graft of an identical row would waste its matches.
        if p == l.record.elite {
            k = OPERATORS.iter().position(|o| *o == Contrast).unwrap();
            p.contrast(r, size.max(0.1));
        }
        l.record.operators[k].tried += 1;
        (k, p)
    }

    /// One round of within-lineage search. Nothing here compares lineages.
    fn develop(&mut self, i: usize) {
        let c = self.c;
        let pool: Vec<_> = (0..c.children).map(|_| self.mutate(i)).collect();
        let sum = |v: &[f64]| v.iter().sum::<f64>();
        let first = self.fixtures(c.screen_pairs, Panel::Develop(i));
        let all: Vec<_> = pool.iter().map(|(_, p)| p).collect();
        let mut score: Vec<f64> = self.play(&all, &first).iter().map(|v| sum(v)).collect();
        let mut order: Vec<_> = (0..pool.len()).collect();
        order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
        order.truncate(c.survivors);
        let second = self.fixtures(c.screen_pairs, Panel::Develop(i));
        let kept: Vec<_> = order.iter().map(|&k| all[k]).collect();
        for (&k, v) in order.iter().zip(self.play(&kept, &second)) {
            score[k] += sum(&v);
        }
        self.spent.screen += (c.children + c.survivors) * c.screen_pairs;
        let best = order
            .into_iter()
            .max_by(|&a, &b| score[a].total_cmp(&score[b]).then(b.cmp(&a)))
            .unwrap();
        let (op, child) = &pool[best];

        let fresh = self.fixtures(c.confirm_pairs, Panel::Develop(i));
        let m = self.play(&[child, self.active[i].elite()], &fresh);
        self.spent.confirm += 2 * c.confirm_pairs;
        let (gain, se) = mean_se(&minus(&m[0], &m[1]));
        let accepted = gain > c.confirm_z * se;

        let l = &mut self.active[i];
        l.record.rounds += 1;
        l.record.operators[*op].finalist += 1;
        if accepted {
            l.record.operators[*op].accepted += 1;
            l.record.accepted += 1;
            l.momentum = Some(minus(&child.weights, &l.record.elite.weights));
            l.record.elite = child.clone();
            l.trail.push(child.clone());
        }
        let factor = if accepted { 1.25 } else { 0.95 };
        l.record.step_size = (l.record.step_size * factor).clamp(0.25, 2.5);
    }

    /// Fresh paired test against the champion. It must win overall and must not
    /// be clearly worse against any one group of opponents.
    fn challenge(&mut self, who: &Policy, lineage: Option<usize>, pairs: usize) -> Challenge {
        let fresh = self.fixtures(pairs, Panel::Common);
        let m = self.play(&[who, self.champion()], &fresh);
        let gains = minus(&m[0], &m[1]);
        let (gain, se) = mean_se(&gains);
        let mut accepted = gain > self.c.promote_z * se;
        let by_opponent = std::array::from_fn(|g| {
            let part: Vec<f64> = gains
                .iter()
                .zip(&fresh)
                .filter(|(_, f)| f.group == g)
                .map(|(v, _)| *v)
                .collect();
            let (mean, se) = mean_se(&part);
            accepted &= mean >= -2. * se;
            mean
        });
        Challenge {
            lineage,
            gain,
            se,
            by_opponent,
            accepted,
        }
    }

    fn crown(&mut self, who: &Policy, lineage: Option<usize>) {
        if !self.hall.contains(who) {
            self.hall.push(who.clone());
        }
        if let Some(l) = self
            .active
            .iter_mut()
            .find(|l| Some(l.record.id) == lineage)
        {
            l.record.promotions += 1;
        }
        self.champion_lineage = lineage;
        self.champions.push(who.clone());
    }

    fn review(&mut self) -> Review {
        let c = self.c;
        let at = self.spent.total();
        let panel = self.fixtures(c.review_pairs, Panel::Common);
        let champion = self.champion().clone();
        let mut entrants = vec![&champion];
        entrants.extend(self.active.iter().map(Lineage::elite));
        let moved: Vec<_> = self
            .active
            .iter()
            .map(|l| l.snapshot != *l.elite())
            .collect();
        entrants.extend(
            self.active
                .iter()
                .zip(&moved)
                .filter(|(_, m)| **m)
                .map(|(l, _)| &l.snapshot),
        );
        let played = self.play(&entrants, &panel);
        self.spent.review += entrants.len() * c.review_pairs;
        let n = self.active.len();
        let scores = &played[1..=n];
        let mut before = played[n + 1..].iter();
        let signatures: Vec<_> = self
            .active
            .iter()
            .map(|l| self.probe.signature(l.elite()))
            .collect();
        let signature = self.probe.signature(&champion);
        let standings: Vec<Standing> = (0..n)
            .map(|i| {
                let (d, d_se) = mean_se(&minus(&scores[i], &played[0]));
                let (p, p_se) = if moved[i] {
                    mean_se(&minus(&scores[i], before.next().unwrap()))
                } else {
                    (0., 0.)
                };
                let l = &self.active[i];
                Standing {
                    lineage: l.record.id,
                    rounds: l.record.rounds,
                    protected: l.protected(c),
                    margin: mean(&scores[i]),
                    versus_champion: d,
                    versus_champion_se: d_se,
                    progress: p,
                    progress_se: p_se,
                    preference_distance: Probe::distance(&signatures[i], &signature),
                }
            })
            .collect();
        for l in &mut self.active {
            l.snapshot = l.record.elite.clone();
        }

        let best = (0..n)
            .max_by(|&a, &b| {
                standings[a]
                    .margin
                    .total_cmp(&standings[b].margin)
                    .then(b.cmp(&a))
            })
            .unwrap();
        let challenge = (standings[best].versus_champion > 0.).then(|| {
            let who = self.active[best].elite().clone();
            let result = self.challenge(&who, Some(standings[best].lineage), c.promote_pairs);
            self.spent.promote += 2 * c.promote_pairs;
            if result.accepted {
                self.crown(&who, result.lineage);
            }
            result
        });
        if !challenge.as_ref().is_some_and(|x| x.accepted) {
            self.champions.push(champion);
        }

        // Retire at most one. Protected lineages and the champion's are exempt.
        let mature: Vec<_> = (0..n)
            .filter(|&i| {
                !standings[i].protected && Some(standings[i].lineage) != self.champion_lineage
            })
            .collect();
        let twin = |i: usize| {
            (0..n).any(|j| {
                let ahead = standings[j].margin > standings[i].margin
                    || (standings[j].margin == standings[i].margin
                        && (j < i || Some(standings[j].lineage) == self.champion_lineage));
                j != i
                    && ahead
                    && (scores[i] == scores[j]
                        || Probe::distance(&signatures[i], &signatures[j]) < 0.01)
            })
        };
        let can_restart = self.left() >= c.minimum_evaluations();
        let mut extended = Vec::new();
        let mut leaving = None;
        if can_restart || n > c.lineages.min(2) {
            leaving = mature
                .iter()
                .copied()
                .find(|&i| twin(i))
                .map(|i| (i, Retirement::Duplicate));
            if leaving.is_none() {
                let mut behind = Vec::new();
                for &i in &mature {
                    // Judged against the leader, not only against the champion.
                    let (gap, se) = mean_se(&minus(&scores[best], &scores[i]));
                    if i == best || gap <= se {
                        continue;
                    }
                    let r = &mut self.active[i].record;
                    if standings[i].progress > standings[i].progress_se
                        && r.extensions_used < c.extensions
                    {
                        r.extensions_used += 1;
                        extended.push(r.id);
                    } else {
                        behind.push(i);
                    }
                }
                leaving = behind
                    .into_iter()
                    .min_by(|&a, &b| standings[a].margin.total_cmp(&standings[b].margin))
                    .map(|i| (i, Retirement::Behind));
            }
        }
        let retired = leaving.map(|(i, why)| {
            let mut r = self.active.remove(i).record;
            r.retired_at = Some(self.spent.total());
            r.retirement = Some(why);
            if !self.hall.contains(&r.elite) {
                self.hall.push(r.elite.clone());
            }
            let id = r.id;
            self.retired.push(r);
            id
        });
        // Too late to protect a newcomer? Then the survivors share its turns.
        let born = (retired.is_some() && can_restart).then(|| {
            let origin = if self.founders.len() % 2 == 0 {
                Origin::Fork
            } else {
                Origin::Fresh
            };
            self.spawn(origin, None)
        });
        Review {
            at,
            standings,
            challenge,
            extended,
            retired,
            born,
        }
    }

    /// Common panel for every survivor and two earlier champions, then all the
    /// remaining budget on one fresh paired confirmation.
    fn finish(&mut self) -> Challenge {
        let c = self.c;
        let champion = self.champion().clone();
        let mut entrants: Vec<(Option<usize>, Policy)> = Vec::new();
        let mut add = |id: Option<usize>, p: &Policy| {
            if *p != champion && entrants.iter().all(|(_, q)| q != p) {
                entrants.push((id, p.clone()));
            }
        };
        self.active
            .iter()
            .for_each(|l| add(Some(l.record.id), l.elite()));
        let mut earlier = self.champions.clone();
        earlier.dedup();
        earlier
            .iter()
            .rev()
            .skip(1)
            .take(2)
            .for_each(|p| add(None, p));
        let (id, who) = if entrants.is_empty() {
            (self.champion_lineage, champion)
        } else {
            let panel = self.fixtures(c.review_pairs, Panel::Common);
            let policies: Vec<_> = entrants.iter().map(|(_, p)| p).collect();
            let score: Vec<f64> = self
                .play(&policies, &panel)
                .iter()
                .map(|v| mean(v))
                .collect();
            self.spent.finish += entrants.len() * c.review_pairs;
            let best = (0..score.len())
                .max_by(|&a, &b| score[a].total_cmp(&score[b]).then(b.cmp(&a)))
                .unwrap();
            entrants.swap_remove(best)
        };
        let rest = self.left();
        let result = self.challenge(&who, id, rest / 2);
        self.spent.finish += rest;
        if result.accepted {
            self.crown(&who, id);
        } else {
            self.champions.push(self.champion().clone());
        }
        result
    }
}

/// Protected-lineage search with exactly `config.evaluations` callback calls.
///
/// The callback contract is that of `evolve`: the colour-balanced margin of the
/// first policy, deterministic, free of side effects. Same inputs give the same
/// result on any number of threads. Panics if `config.validate()` fails.
pub fn incubate<F>(initial: Policy, seed: u32, config: &Config, evaluate: F) -> Incubation
where
    F: Fn(&Policy, &Policy, u32) -> f64 + Sync,
{
    assert!(
        initial.validate(initial.actions, initial.features),
        "invalid initial policy"
    );
    if let Err(e) = config.validate() {
        panic!("invalid incubation config: {e}");
    }
    let mut s = Search {
        c: config,
        seed,
        evaluate: &evaluate,
        calls: AtomicUsize::new(0),
        spent: Spending::default(),
        rng: stream(seed, 1),
        used: HashSet::new(),
        probe: Probe::new(seed, initial.actions, initial.features),
        active: Vec::new(),
        retired: Vec::new(),
        hall: vec![initial.clone()],
        champions: vec![initial.clone()],
        champion_lineage: Some(0),
        founders: Vec::new(),
    };
    s.spawn(Origin::Initial, Some(initial));
    for k in 1..config.lineages {
        s.spawn(
            if k % 2 == 0 {
                Origin::Fork
            } else {
                Origin::Fresh
            },
            None,
        );
    }
    let mut reviews = Vec::new();
    let mut cycles = 0;
    while s.left() >= config.final_cost() + s.active.len() * config.round_cost() {
        for i in 0..s.active.len() {
            s.develop(i);
        }
        cycles += 1;
        if cycles % config.review_every == 0
            && s.left() >= config.final_cost() + config.review_cost()
        {
            reviews.push(s.review());
        }
    }
    let final_challenge = s.finish();
    assert_eq!(s.spent.total(), config.evaluations);
    assert_eq!(s.calls.load(Ordering::Relaxed), config.evaluations);
    let mut lineages = s.retired;
    lineages.extend(s.active.into_iter().map(|l| l.record));
    lineages.sort_by_key(|l| l.id);
    Incubation {
        champions: s.champions,
        report: Report {
            seed,
            config: config.clone(),
            spending: s.spent,
            reviews,
            final_challenge,
            champion_lineage: s.champion_lineage,
            lineages,
        },
    }
}
