//! Evolution strategy for contextual policies: every candidate moves the search a little, none is adopted whole.
//!
//! One centre policy is trained. Each generation draws random directions, tries every one forwards and backwards
//! on one fixture, and moves the centre by the rank-weighted sum of all of them. A direction is tried either in
//! a duel (forward against backward, one call) or against the pool (forward and backward each meet the same past
//! centre in the same match, two calls). Directions share a few fixtures per generation. The only signal is the match margin: no labels, no shaping.
//! Some of the pool fixtures can be given to a field of practice opponents (`evolution_strategy_in_field`).
use super::Policy;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Costs are callback calls, as in `incubate`. One call is two matches when the callback plays both colours.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EsConfig {
    /// Exact number of callback calls, the final selection included.
    pub evaluations: usize,
    /// Directions per generation tried by a duel, one call each, and the match seeds they share.
    pub duels: usize,
    pub duel_seeds: usize,
    /// Directions per generation tried against past centres, two calls each, and the fixtures they share.
    pub pools: usize,
    pub pool_seeds: usize,
    /// Size of a trial change, in units of each weight's natural scale (0.55 for a bias or a hinge gain,
    /// 1/sqrt(features) for the rest, as in the mutation search).
    pub sigma: f64,
    /// Typical move of a weight per generation, in units of sigma, when the results are pure noise.
    pub step: f64,
    pub momentum: f64,
    /// Share of the training calls during which only the linear part is trained.
    pub linear_share: f64,
    /// Centres saved at equal spacing. They are the past opponents, and the last four can be submitted.
    pub snapshots: usize,
    /// Share of the calls for the final round robin.
    pub selection_share: f64,
    /// Policy rows that a comparison run has and this one lacks. Their random numbers are passed over, so both runs
    /// meet the same opponents on the same seeds and try the same changes in the rows they share.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skipped_rows: usize,
    /// Practice opponents, by names that the callback understands, and how many of the `pool_seeds` fixtures of every
    /// generation go to them, in turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub field: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub field_seeds: usize,
}
fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Last four snapshots, and the averages of the centre over the last quarter and the last half.
const FINALISTS: usize = 6;
const GAMES: usize = FINALISTS * (FINALISTS - 1) / 2;

impl EsConfig {
    pub fn for_budget(evaluations: usize, linear_share: f64) -> Self {
        Self {
            evaluations,
            duels: 64,
            duel_seeds: 8,
            pools: 32,
            pool_seeds: 4,
            sigma: 0.35,
            step: 0.05,
            momentum: 0.9,
            linear_share,
            snapshots: 12,
            selection_share: 0.05,
            skipped_rows: 0,
            field: vec![],
            field_seeds: 0,
        }
    }
    /// With these practice opponents in `seeds` of the pool fixtures.
    pub fn with_field(self, field: Vec<String>, seeds: usize) -> Self {
        Self { field, field_seeds: seeds, ..self }
    }
    /// Calls of a full generation.
    pub fn generation_cost(&self) -> usize {
        self.duels + 2 * self.pools
    }
    /// Fixtures of the round robin of a run without a field. They set the cost of the selection of every run.
    pub fn selection_seeds(&self) -> usize {
        ((self.evaluations as f64 * self.selection_share) as usize / GAMES).max(2)
    }
    pub fn selection_calls(&self) -> usize {
        self.selection_seeds() * GAMES
    }
    /// Fixtures of the round robin and fixtures against the field. About half of the calls go to each, and the total is
    /// that of a run without a field: 2 x 15 calls of the round robin pay for 5 x 6.
    fn selection_split(&self) -> (usize, usize) {
        let all = self.selection_seeds();
        if self.field.is_empty() { return (all, 0) }
        let k = (all / 4).max(1);
        (all - 2 * k, 5 * k)
    }
    pub fn training_calls(&self) -> usize {
        self.evaluations.saturating_sub(self.selection_calls())
    }
    pub fn generations(&self) -> usize {
        self.training_calls().div_ceil(self.generation_cost())
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.duels == 0 || self.duel_seeds == 0 || self.pool_seeds == 0 {
            return Err("duels and fixtures must be positive".into());
        }
        let positive = |x: f64| x.is_finite() && x > 0.;
        if !positive(self.sigma) || !positive(self.step) || !positive(self.selection_share) {
            return Err("sigma, step and selection_share must be positive".into());
        }
        if !(0. ..1.).contains(&self.momentum) || !(0. ..=1.).contains(&self.linear_share) {
            return Err("momentum must be in 0..1 and linear_share in 0..=1".into());
        }
        if self.field.is_empty() != (self.field_seeds == 0) || self.field_seeds > self.pool_seeds {
            return Err(format!("a field takes 1 to {} of the pool fixtures", self.pool_seeds));
        }
        let (robin, field) = self.selection_split();
        if !self.field.is_empty() && (robin < 2 || field < self.field.len()) {
            return Err("too few calls for a final selection against every opponent of the field".into());
        }
        if self.snapshots < 4 || self.generations() < self.snapshots {
            return Err(format!("need at least 4 snapshots and a generation for each, got {} generations", self.generations()));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Generation {
    /// Training calls spent, this generation included.
    pub at: usize,
    pub directions: usize,
    /// Root mean square difference between forward and backward, in points, by duel and against the pool.
    pub spread: [f64; 2],
    /// Size of the smoothed update. 1 is what pure noise gives; more means that generations agree.
    pub drive: f64,
    /// Size of the centre in natural units per weight. Trial changes have size sigma.
    pub size: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub field: Vec<FieldResult>,
}
/// One fixture of a generation against a practice opponent.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldResult {
    /// Place in `EsConfig::field`.
    pub opponent: usize,
    /// Mean margin of the trial changes, both ways.
    pub margin: f64,
    /// As `Generation::spread`.
    pub spread: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EsReport {
    pub config: EsConfig,
    /// Weights trained in the first part and at the end.
    pub weights: [usize; 2],
    pub training_calls: usize,
    pub selection_calls: usize,
    pub generations: Vec<Generation>,
    /// Mean margin of each finalist against the other five. With a field, the mean of that and of its lead over the
    /// average finalist against the field.
    pub finalists: Vec<(String, f64)>,
    /// Mean margin of each finalist against each opponent of the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub field: Vec<Vec<f64>>,
    pub chosen: usize,
    /// Mean margin of the chosen finalist over the runner-up in their own matches, and its standard error.
    pub lead: (f64, f64),
}

impl EsReport {
    /// One line per practice opponent: margins over the run, and those of the chosen finalist.
    pub fn field_lines(&self) -> Vec<String> {
        let half = self.generations.len() / 2;
        let mean = |part: &[Generation], k: usize, f: fn(&FieldResult) -> f64| {
            let v: Vec<f64> = part.iter().flat_map(|g| &g.field).filter(|r| r.opponent == k).map(f).collect();
            v.iter().sum::<f64>() / v.len() as f64
        };
        self.config.field.iter().enumerate().map(|(k, name)| {
            let [a, b] = [&self.generations[..half], &self.generations[half..]].map(|g| mean(g, k, |r| r.margin));
            format!("against {name}: {a:+.1} in the first half, {b:+.1} in the second, spread {:.1}; the chosen one {:+.1}",
                mean(&self.generations, k, |r| r.spread), self.field[self.chosen][k])
        }).collect()
    }
}

pub struct EsResult {
    /// Founder, the snapshots, then the submitted policy.
    pub champions: Vec<Policy>,
    pub report: EsReport,
}

/// SplitMix64. The shared 32-bit generator would repeat itself within one long run.
struct Draws(u64);
impl Draws {
    fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// Pass over n normal draws, two steps each.
    fn skip_normals(&mut self, n: usize) {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(2 * n as u64))
    }
    fn unit(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn index(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize
    }
    fn normal(&mut self) -> f64 {
        (-2. * (1. - self.unit()).ln()).sqrt() * (std::f64::consts::TAU * self.unit()).cos()
    }
}

/// Seeds kept for held-out evaluation are never played in training.
const HELD_OUT: std::ops::Range<u32> = 900_000..1_000_000;
struct Seeds {
    rng: Draws,
    used: HashSet<u32>,
}
impl Seeds {
    fn next(&mut self) -> u32 {
        loop {
            let s = (self.rng.bits() >> 33) as u32;
            if !HELD_OUT.contains(&s) && self.used.insert(s) {
                return s;
            }
        }
    }
}

impl Policy {
    fn row(&self) -> usize {
        3 * self.features + 5
    }
    /// Natural scale of every weight, and whether it belongs to the linear part.
    fn scales(&self) -> (Vec<f64>, Vec<bool>) {
        let f = self.features;
        let small = 1. / (f as f64).sqrt();
        (0..self.weights.len())
            .map(|i| {
                let j = i % self.row();
                let gain = j == f + 1 || j == 2 * f + 3;
                (if j == 0 || gain { 0.55 } else { small }, j <= f)
            })
            .unzip()
    }
    fn moved(&self, by: &[f64], scale: &[f64], factor: f64) -> Self {
        let mut p = self.clone();
        for ((w, d), s) in p.weights.iter_mut().zip(by).zip(scale) {
            *w = (*w + factor * s * d).clamp(-8., 8.)
        }
        p
    }
    /// Give unused hinges random conditions. Their gain stays zero, so no choice changes, but a trial change of
    /// the gain now has an effect to measure.
    fn seed_hinges(&mut self, rng: &mut Draws) {
        let (f, width) = (self.features, self.row());
        let small = 1. / (f as f64).sqrt();
        for row in self.weights.chunks_exact_mut(width) {
            for h in row[1 + f..].chunks_exact_mut(f + 2) {
                if h.iter().all(|w| *w == 0.) {
                    h[1] = 0.55 * rng.normal();
                    for w in &mut h[2..] {
                        *w = small * rng.normal()
                    }
                }
            }
        }
    }
}

fn mean_policy(sum: &[f64], n: usize, like: &Policy) -> Policy {
    let mut p = like.clone();
    for (w, s) in p.weights.iter_mut().zip(sum) {
        *w = s / n as f64
    }
    p
}
/// Signed ranks of the differences, scaled to unit root mean square. A few extreme matches cannot dominate.
fn shape(d: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..d.len()).collect();
    order.sort_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs()));
    let mut u = vec![0.; d.len()];
    for (rank, &i) in order.iter().enumerate() {
        if d[i] != 0. {
            u[i] = (rank + 1) as f64 * d[i].signum()
        }
    }
    let rms = (u.iter().map(|x| x * x).sum::<f64>() / u.len() as f64).sqrt();
    if rms > 0. {
        u.iter_mut().for_each(|x| *x /= rms)
    }
    u
}
fn rms(v: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = v.fold((0., 0), |(s, n), x| (s + x * x, n + 1));
    (sum / f64::max(n as f64, 1.)).sqrt()
}

/// Train from `founder`. The callback returns the colour-balanced margin of the first policy over the second and
/// must be deterministic and antisymmetric. Results do not depend on the number of threads.
pub fn evolution_strategy<F>(founder: Policy, seed: u32, c: &EsConfig, evaluate: F) -> EsResult
where
    F: Fn(&Policy, &Policy, u32) -> f64 + Sync,
{
    assert!(c.field.is_empty(), "the field needs evolution_strategy_in_field");
    evolution_strategy_in_field(founder, seed, c, |p, q, _, s| evaluate(p, q, s))
}
/// The same with practice opponents. With Some(k) the second side is opponent k of `c.field`. It can be that
/// policy, a past centre, under a plan, or a side of its own that ignores the policy.
///
/// Only the opponent changes: match seeds, past centres and random directions are drawn as in a run without a field. Both
/// ends of a direction meet the same opponent in the same match, so its strength cancels in their difference. Each
/// field fixture ranks its directions apart, so an opponent that makes margins wild or tame has no more or less say.
pub fn evolution_strategy_in_field<F>(founder: Policy, seed: u32, c: &EsConfig, evaluate: F) -> EsResult
where
    F: Fn(&Policy, &Policy, Option<usize>, u32) -> f64 + Sync,
{
    c.validate().unwrap_or_else(|e| panic!("invalid ES config: {e}"));
    let mut rng = Draws((seed as u64) << 32 | 0x4553);
    let mut seeds = Seeds { rng: Draws((seed as u64) << 32 | 0x5345_4544), used: HashSet::new() };
    let (scale, linear) = founder.scales();
    let mut centre = founder;
    centre.seed_hinges(&mut rng);
    // The last rows are the missing ones: two hinges each at the start, then a full or a linear row per direction.
    let features = centre.features;
    rng.skip_normals(c.skipped_rows * 2 * (features + 1));
    let n = scale.len();
    let count = |all: bool| linear.iter().filter(|l| all || **l).count();
    let mut past = vec![centre.clone()];
    let mut path = vec![0.; n];
    let (mut quarter, mut half) = ((vec![0.; n], 0), (vec![0.; n], 0));
    let mut log = Vec::new();
    let generations = c.generations();
    let mut spent = 0;
    for g in 0..generations {
        // A short last generation keeps the proportions and spends what is left exactly.
        let budget = c.generation_cost().min(c.training_calls() - spent);
        let pools = c.pools * budget / c.generation_cost();
        let duels = budget - 2 * pools;
        let k = duels + pools;
        let only_linear = (g as f64) < c.linear_share * generations as f64;
        let directions: Vec<Vec<f64>> = (0..k)
            .map(|_| {
                let d = (0..n).map(|i| if only_linear && !linear[i] { 0. } else { rng.normal() }).collect();
                rng.skip_normals(c.skipped_rows * if only_linear { features + 1 } else { 3 * features + 5 });
                d
            })
            .collect();
        let pairs: Vec<[Policy; 2]> =
            directions.par_iter().map(|d| [1., -1.].map(|s| centre.moved(d, &scale, s * c.sigma))).collect();
        let duel_seeds: Vec<u32> = (0..c.duel_seeds).map(|_| seeds.next()).collect();
        let pool: Vec<(usize, u32)> = (0..c.pool_seeds).map(|_| (rng.index(past.len()), seeds.next())).collect();
        // The first fixtures are the field's.
        let opponent = |slot: usize| (slot < c.field_seeds).then(|| (g * c.field_seeds + slot) % c.field.len());
        let margins: Vec<f64> = (0..budget)
            .into_par_iter()
            .with_max_len(1)
            .map(|t| {
                let m = if t < duels {
                    evaluate(&pairs[t][0], &pairs[t][1], None, duel_seeds[t % c.duel_seeds])
                } else {
                    let (n, back) = ((t - duels) / 2, (t - duels) % 2);
                    let (rival, s) = pool[n % c.pool_seeds];
                    evaluate(&pairs[duels + n][back], &past[rival], opponent(n % c.pool_seeds), s)
                };
                assert!(m.is_finite(), "margin must be finite");
                m
            })
            .collect();
        spent += budget;
        let versus: Vec<f64> = margins[duels..].chunks_exact(2).map(|m| m[0] - m[1]).collect();
        let mut shaped = vec![0.; pools];
        let mut field = vec![];
        for slot in 0..=c.field_seeds {
            let group: Vec<usize> = (0..pools).filter(|n| (n % c.pool_seeds).min(c.field_seeds) == slot).collect();
            if group.is_empty() { continue }
            let d: Vec<f64> = group.iter().map(|&n| versus[n]).collect();
            group.iter().zip(shape(&d)).for_each(|(&n, u)| shaped[n] = u);
            if slot < c.field_seeds {
                let sum: f64 = group.iter().map(|n| margins[duels + 2 * n] + margins[duels + 2 * n + 1]).sum();
                field.push(FieldResult { opponent: opponent(slot).unwrap(), margin: sum / 2. / group.len() as f64, spread: rms(d.into_iter()) })
            }
        }
        // Under pure noise each entry of the combined direction, and so of the path, has unit variance.
        let weight = [shape(&margins[..duels]), shaped].concat();
        let fade = (1. - c.momentum * c.momentum).sqrt() / (k as f64).sqrt();
        path.par_iter_mut().enumerate().for_each(|(i, p)| {
            let sum: f64 = directions.iter().zip(&weight).map(|(d, u)| u * d[i]).sum();
            *p = c.momentum * *p + fade * sum
        });
        // A short last generation carries less evidence and moves less.
        let share = (budget as f64 / c.generation_cost() as f64).sqrt();
        centre = centre.moved(&path, &scale, c.step * c.sigma * share);
        for (from, (sum, n)) in [(4 * g >= 3 * generations, &mut quarter), (2 * g >= generations, &mut half)] {
            if from {
                sum.iter_mut().zip(&centre.weights).for_each(|(s, w)| *s += w);
                *n += 1
            }
        }
        if (g + 1) * c.snapshots / generations > g * c.snapshots / generations {
            past.push(centre.clone())
        }
        log.push(Generation {
            at: spent,
            directions: k,
            spread: [rms(margins[..duels].iter().copied()), rms(versus.iter().copied())],
            drive: rms(path.iter().zip(&linear).filter(|(_, l)| !only_linear || **l).map(|(p, _)| *p)),
            size: rms(centre.weights.iter().zip(&scale).zip(&linear).filter(|(_, l)| **l).map(|((w, s), _)| w / s)),
            field,
        });
    }

    // The run's own last policies meet each other. Without a field nothing outside the run has a say.
    let mut names: Vec<String> = (past.len() - 4..past.len()).map(|i| format!("snapshot {i}")).collect();
    names.extend(["mean of last quarter".to_string(), "mean of last half".to_string()]);
    let mut finalists = past[past.len() - 4..].to_vec();
    finalists.push(mean_policy(&quarter.0, quarter.1, &centre));
    finalists.push(mean_policy(&half.0, half.1, &centre));
    let games: Vec<(usize, usize)> = (0..FINALISTS).flat_map(|a| (0..a).map(move |b| (a, b))).collect();
    let (robin, field_fixtures) = c.selection_split();
    let panel: Vec<u32> = (0..robin).map(|_| seeds.next()).collect();
    let margins: Vec<f64> = (0..GAMES * panel.len())
        .into_par_iter()
        .map(|t| {
            let (a, b) = games[t / panel.len()];
            let m = evaluate(&finalists[a], &finalists[b], None, panel[t % panel.len()]);
            assert!(m.is_finite(), "margin must be finite");
            m
        })
        .collect();
    let mut score = [0.; FINALISTS];
    for (&(a, b), m) in games.iter().zip(margins.chunks_exact(panel.len())) {
        let mean = m.iter().sum::<f64>() / panel.len() as f64 / (FINALISTS - 1) as f64;
        score[a] += mean;
        score[b] -= mean
    }
    // All finalists meet the same field: a plan is played by the last centre.
    let panel_field: Vec<u32> = (0..field_fixtures).map(|_| seeds.next()).collect();
    let met: Vec<f64> = (0..FINALISTS * field_fixtures)
        .into_par_iter()
        .map(|t| {
            let (f, k) = (t / field_fixtures, t % field_fixtures);
            let m = evaluate(&finalists[f], &past[past.len() - 1], Some(k % c.field.len()), panel_field[k]);
            assert!(m.is_finite(), "margin must be finite");
            m
        })
        .collect();
    let mut field = vec![];
    if field_fixtures > 0 {
        field = met.chunks_exact(field_fixtures).map(|m| (0..c.field.len()).map(|k| {
            let v: Vec<f64> = m.iter().skip(k).step_by(c.field.len()).copied().collect();
            v.iter().sum::<f64>() / v.len() as f64
        }).collect()).collect();
        let mean: Vec<f64> = field.iter().map(|m: &Vec<f64>| m.iter().sum::<f64>() / m.len() as f64).collect();
        let all = mean.iter().sum::<f64>() / FINALISTS as f64;
        score.iter_mut().zip(mean).for_each(|(s, m)| *s = (*s + m - all) / 2.)
    }
    let mut order: Vec<usize> = (0..FINALISTS).collect();
    order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(b.cmp(&a)));
    let (first, second) = (order[0], order[1]);
    let game = games.iter().position(|&(a, b)| (a, b) == (first.max(second), first.min(second))).unwrap();
    let sign = if first > second { 1. } else { -1. };
    let head: Vec<f64> = margins[game * panel.len()..][..panel.len()].iter().map(|m| sign * m).collect();
    let mean = head.iter().sum::<f64>() / head.len() as f64;
    let var = head.iter().map(|m| (m - mean).powi(2)).sum::<f64>() / (head.len() - 1).max(1) as f64;
    assert_eq!(spent + margins.len() + met.len(), c.evaluations);
    let mut champions = past;
    champions.push(finalists[first].clone());
    EsResult {
        champions,
        report: EsReport {
            config: c.clone(),
            weights: [count(c.linear_share == 0.), count(c.linear_share < 1.)],
            training_calls: spent,
            selection_calls: margins.len() + met.len(),
            generations: log,
            finalists: names.into_iter().zip(score).collect(),
            field,
            chosen: first,
            lead: (mean, (var / head.len() as f64).sqrt()),
        },
    }
}

/// How well one call tells a trial change from its opposite, around a given policy. For sizing only.
/// Returns (points of true difference, points of noise) per duel, from `directions * seeds` calls.
pub fn probe<F>(centre: &Policy, seed: u32, sigma: f64, only_linear: bool, directions: usize, seeds: usize, evaluate: F) -> (f64, f64)
where
    F: Fn(&Policy, &Policy, u32) -> f64 + Sync,
{
    assert!(directions > 1 && seeds > 1);
    let mut rng = Draws((seed as u64) << 32 | 0x5052);
    let mut panel = Seeds { rng: Draws((seed as u64) << 32 | 0x5053), used: HashSet::new() };
    let panel: Vec<u32> = (0..seeds).map(|_| panel.next()).collect();
    let (scale, linear) = centre.scales();
    let mut centre = centre.clone();
    centre.seed_hinges(&mut rng);
    let pairs: Vec<[Policy; 2]> = (0..directions)
        .map(|_| {
            let d: Vec<f64> = linear.iter().map(|&l| if only_linear && !l { 0. } else { rng.normal() }).collect();
            [1., -1.].map(|s| centre.moved(&d, &scale, s * sigma))
        })
        .collect();
    let m: Vec<f64> = (0..directions * seeds)
        .into_par_iter()
        .map(|t| evaluate(&pairs[t / seeds][0], &pairs[t / seeds][1], panel[t % seeds]))
        .collect();
    let (mut within, mut means) = (0., 0.);
    for row in m.chunks_exact(seeds) {
        let mean = row.iter().sum::<f64>() / seeds as f64;
        within += row.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (seeds - 1) as f64 / directions as f64;
        means += mean * mean / directions as f64
    }
    ((means - within / seeds as f64).max(0.).sqrt(), within.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    const ACTIONS: usize = 6;
    const FEATURES: usize = 12;

    /// Choices in random states are worth points that a hidden policy sets. Noise is that of a match.
    fn game(target: &Policy, actions: usize, features: usize, noise: f64) -> impl Fn(&Policy, &Policy, u32) -> f64 + Sync + '_ {
        move |p, q, seed| {
            if p == q {
                return 0.;
            }
            let mut r = Draws(seed as u64);
            let mut sum = 0.;
            for _ in 0..40 {
                let x: Vec<Vec<f64>> = (0..actions).map(|_| (0..features).map(|_| 2. * r.unit() - 1.).collect()).collect();
                let pick = |p: &Policy| (0..actions).max_by(|&a, &b| p.score(a, &x[a]).total_cmp(&p.score(b, &x[b]))).unwrap();
                let worth = |a: usize| target.score(a, &x[a]);
                sum += worth(pick(p)) - worth(pick(q))
            }
            // Noise that turns round with the sides, as a colour-balanced match does.
            let tag = |p: &Policy| p.weights.iter().fold(7u64, |h, w| (h ^ w.to_bits()).wrapping_mul(0x0100_0000_01b3));
            let (a, b) = (tag(p), tag(q));
            sum + noise * if a < b { 1. } else { -1. } * Draws(a ^ b ^ seed as u64).normal()
        }
    }
    fn target() -> Policy {
        let mut r = Draws(99);
        let p = Policy::new(ACTIONS, FEATURES);
        let (scale, linear) = p.scales();
        let d: Vec<f64> = linear.iter().map(|&l| if l { r.normal() } else { 0. }).collect();
        p.moved(&d, &scale, 1.)
    }
    fn config(share: f64) -> EsConfig {
        EsConfig { snapshots: 6, ..EsConfig::for_budget(4_000, share) }
    }

    #[test]
    fn seed_draw_skips_reserved_and_previously_used_values() {
        // This stream starts inside the reserved interval. No match is played.
        let mut raw = Draws(48821);
        let reserved = (raw.bits() >> 33) as u32;
        assert!((900_000..1_000_000).contains(&reserved));
        let used = (raw.bits() >> 33) as u32;
        let fresh = (raw.bits() >> 33) as u32;
        let mut seeds = Seeds { rng: Draws(48821), used: HashSet::from([used]) };
        assert_eq!(seeds.next(), fresh);
        assert!(seeds.used.contains(&fresh));
    }

    #[test]
    fn spends_exactly_the_budget_on_fresh_seeds() {
        for (budget, share) in [(4_000, 0.), (4_006, 0.5), (30_000, 0.5)] {
            let calls = AtomicUsize::new(0);
            let seen = std::sync::Mutex::new(HashSet::new());
            let c = EsConfig::for_budget(budget, share);
            let out = evolution_strategy(Policy::new(2, 2), 5, &c, |p, q, s| {
                calls.fetch_add(1, Relaxed);
                seen.lock().unwrap().insert(s);
                p.weights[0] - q.weights[0]
            });
            assert_eq!(calls.into_inner(), budget);
            assert_eq!(out.report.training_calls + out.report.selection_calls, budget);
            assert_eq!(out.champions.len(), 1 + 12 + 1);
            let seen = seen.into_inner().unwrap();
            // The last generation may spend only part of its fixture budget.
            let complete = c.training_calls() / c.generation_cost();
            let tail = c.training_calls() % c.generation_cost();
            let tail_pools = c.pools * tail / c.generation_cost();
            let tail_duels = tail - 2 * tail_pools;
            let expected = complete * (c.duel_seeds + c.pool_seeds)
                + tail_pools.min(c.pool_seeds) + tail_duels.min(c.duel_seeds)
                + c.selection_seeds();
            assert_eq!(seen.len(), expected);
            assert!(!seen.iter().any(|s| HELD_OUT.contains(s)))
        }
        assert!(EsConfig::for_budget(400, 0.).validate().is_err())
    }
    #[test]
    fn learns_a_hidden_policy_through_noise() {
        let t = target();
        let clean = game(&t, ACTIONS, FEATURES, 0.);
        for share in [0., 0.5] {
            let out = evolution_strategy(Policy::new(ACTIONS, FEATURES), 3, &config(share), game(&t, ACTIONS, FEATURES, 8.));
            let gain = |p: &Policy, q: &Policy| (1..200).map(|s| clean(p, q, s)).sum::<f64>() / 199.;
            let (won, possible) = (gain(out.champions.last().unwrap(), &out.champions[0]), gain(&t, &out.champions[0]));
            println!("share {share}: {won:.1} of {possible:.1}");
            assert!(won > 0.6 * possible, "{won} of {possible}")
        }
    }
    /// Sizing by hand, on a made-up game with the real coach's shape: SIGMA STEP MOMENTUM from the environment.
    #[test]
    #[ignore]
    fn sizing() {
        let var = |k: &str, d: f64| std::env::var(k).map_or(d, |v| v.parse().unwrap());
        let (actions, features) = (21, 75);
        for share in [0., 0.5] {
            let mut won = vec![];
            for seed in 0..2 {
                let mut r = Draws(500 + seed);
                let mut t = Policy::new(actions, features);
                t.seed_hinges(&mut r);
                let (scale, linear) = t.scales();
                let d: Vec<f64> = (0..scale.len()).map(|i| {
                    let gain = !linear[i] && scale[i] == 0.55 && t.weights[i] == 0.;
                    if linear[i] || gain { r.normal() * if gain { 2. } else { 1. } } else { 0. }
                }).collect();
                let t = t.moved(&d, &scale, 1.);
                let clean = game(&t, actions, features, 0.);
                let c = EsConfig { sigma: var("SIGMA", 0.35), step: var("STEP", 0.05), momentum: var("MOMENTUM", 0.9), ..EsConfig::for_budget(8_000, share) };
                let out = evolution_strategy(Policy::new(actions, features), seed as u32, &c, game(&t, actions, features, 6.));
                let zero = &out.champions[0];
                let gain = |p: &Policy| (1..150).map(|s| clean(p, zero, s)).sum::<f64>();
                let best = gain(&t);
                won.push([4, 8, 12, 13].map(|i| (100. * gain(&out.champions[i]) / best).round()));
                if seed == 0 { println!("size {:.2} spread {:.0?} chose {}", out.report.generations.last().unwrap().size, out.report.generations[9].spread, out.report.chosen) }
            }
            println!("share {share}: percent of possible at 1/3, 2/3, end, submitted {won:?}")
        }
    }
    #[test]
    fn linear_part_comes_first_and_hinges_start_silent() {
        let t = target();
        let zero = Policy::new(ACTIONS, FEATURES);
        let out = evolution_strategy(zero.clone(), 3, &config(0.5), game(&t, ACTIONS, FEATURES, 8.));
        let (_, linear) = zero.scales();
        let hinges = |p: &Policy| p.weights.iter().zip(&linear).filter(|(_, l)| !**l).map(|(w, _)| *w).collect::<Vec<_>>();
        let first = &out.champions[0];
        let x = [0.5; FEATURES];
        assert!((0..ACTIONS).all(|a| first.score(a, &x) == 0.));
        assert_eq!(hinges(first), hinges(&out.champions[3]));
        assert_ne!(hinges(first), hinges(&out.champions[5]));
        assert_ne!(first, &out.champions[1]);
        assert_eq!(out.report.weights, [ACTIONS * (FEATURES + 1), ACTIONS * (3 * FEATURES + 5)]);
        assert!(out.champions.iter().all(|p| p.validate(ACTIONS, FEATURES)))
    }
    #[test]
    fn same_result_for_any_number_of_threads() {
        let t = target();
        let run = |threads: usize, seed: u32| {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            pool.install(|| evolution_strategy(Policy::new(ACTIONS, FEATURES), seed, &config(0.), game(&t, ACTIONS, FEATURES, 8.)).champions)
        };
        assert_eq!(run(1, 3), run(4, 3));
        assert_ne!(run(4, 3), run(4, 4))
    }
    /// A run without the extra rows is the longer run whose extra rows never matter: same fixtures, opponents,
    /// trial changes and choice of the submitted policy.
    #[test]
    fn skipped_rows_keep_the_rest_of_the_run_the_same() {
        let t = target();
        for share in [0., 0.5] {
            let run = |rows: usize, skipped_rows: usize| {
                let calls = std::sync::Mutex::new(Vec::new());
                let c = EsConfig { skipped_rows, ..config(share) };
                let clean = game(&t, ACTIONS, FEATURES, 0.);
                let out = evolution_strategy(Policy::new(rows, FEATURES), 3, &c, |p, q, s| {
                    let m = clean(p, q, s);
                    calls.lock().unwrap().push((s, m.to_bits()));
                    m
                });
                let mut calls = calls.into_inner().unwrap();
                calls.sort_unstable();
                (out, calls)
            };
            let ((long, a), (short, b)) = (run(2 * ACTIONS, 0), run(ACTIONS, ACTIONS));
            assert_eq!(a, b);
            assert_eq!(long.champions.len(), short.champions.len());
            for (l, s) in long.champions.iter().zip(&short.champions) {
                assert_eq!(l.weights[..s.weights.len()], s.weights[..])
            }
            assert_eq!(long.report.finalists, short.report.finalists);
            assert_eq!(long.report.weights, short.report.weights.map(|n| 2 * n))
        }
    }
    fn names(n: usize) -> Vec<String> {
        (0..n).map(|k| k.to_string()).collect()
    }
    /// With drawn matches the centre stays, so every call of both runs can be compared.
    #[test]
    fn a_field_changes_the_opponent_and_nothing_else() {
        type Call = (u32, Vec<u64>, Vec<u64>, Option<usize>);
        let run = |c: &EsConfig| {
            let calls = std::sync::Mutex::new(Vec::<Call>::new());
            let bits = |p: &Policy| p.weights.iter().map(|w| w.to_bits()).collect();
            let out = evolution_strategy_in_field(Policy::new(2, 2), 3, c, |p, q, k, s| {
                calls.lock().unwrap().push((s, bits(p), bits(q), k));
                0.
            });
            let mut calls = calls.into_inner().unwrap();
            calls.sort();
            (out.report, calls)
        };
        let plain = config(0.);
        let ((a, x), (b, y)) = (run(&plain), run(&plain.clone().with_field(names(3), 2)));
        assert_eq!((x.len(), y.len(), a.training_calls), (4_000, 4_000, b.training_calls));
        // In the end everybody is the start, but for the rounding of a mean.
        let training = |v: &[Call]| v.iter().filter(|c| (f64::from_bits(c.1[0]) - f64::from_bits(c.2[0])).abs() > 1e-9).map(|c| (c.0, c.1.clone(), c.2.clone())).collect::<Vec<_>>();
        assert_eq!(training(&x).len(), a.training_calls);
        assert_eq!(training(&x), training(&y));
        assert!(x.iter().all(|c| c.3.is_none()));
        // 29 full generations, one with 12 directions against the field, and 15 fixtures of the six finalists.
        let count = |k: usize| y.iter().filter(|c| c.3 == Some(k)).count();
        assert_eq!((0..3).map(count).sum::<usize>(), 29 * 32 + 2 * 12 + 15 * 6);
        assert!((0..3).all(|k| count(k) > 300));
        assert!(b.generations.iter().all(|g| g.field.len() == 2));
        for bad in [plain.clone().with_field(names(3), 0), plain.clone().with_field(vec![], 1), plain.clone().with_field(names(3), 5), plain.clone().with_field(names(16), 2)] {
            assert!(bad.validate().is_err())
        }
    }
    /// A hopeless or a helpless opponent, or one that makes margins wild, moves the centre like any other.
    #[test]
    fn strength_of_the_field_does_not_distort_the_update() {
        let t = target();
        let clean = game(&t, ACTIONS, FEATURES, 0.);
        let run = |threads: usize, offset: f64, factor: f64| {
            let c = config(0.).with_field(names(2), 2);
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            pool.install(|| evolution_strategy_in_field(Policy::new(ACTIONS, FEATURES), 3, &c, |p, q, k, s| {
                let m = (clean(p, q, s) * 64.).round();
                if k == Some(1) { factor * m + offset } else { m }
            }))
        };
        let usual = run(4, 0., 1.);
        for (threads, offset, factor) in [(1, 0., 1.), (4, 1e5, 1.), (4, -1e5, 1.), (4, 0., 32.)] {
            let other = run(threads, offset, factor);
            // The submitted one may differ when wild margins count in points, as the final selection does.
            let n = usual.champions.len() - (factor != 1.) as usize;
            assert_eq!(usual.champions[..n], other.champions[..n]);
            let g = [&usual, &other].map(|r| r.report.generations[0].field[1].margin);
            assert!((g[1] - factor * g[0] - offset).abs() < 1e-6);
        }
    }
    /// A weight that matters against the field alone is learned with it only, and the final choice looks at it.
    #[test]
    fn the_field_teaches_what_self_play_cannot() {
        let run = |c: &EsConfig| evolution_strategy_in_field(Policy::new(2, 2), 3, c, |p, q, k, _| {
            if k.is_some() { p.weights[1] - 50. } else { p.weights[0] - q.weights[0] }
        });
        let (without, with) = (run(&config(0.)), run(&config(0.).with_field(names(2), 2)));
        let last = |r: &EsResult| r.champions.last().unwrap().weights[1];
        assert!(last(&with) > 1. && last(&with) > 3. * last(&without).abs(), "{} {}", last(&with), last(&without));
        let r = &with.report;
        assert_eq!((r.field.len(), r.field[0].len(), r.field_lines().len()), (6, 2, 2));
        assert_eq!(r.field[r.chosen][0], last(&with) - 50.);
        let (most, _) = r.finalists.iter().enumerate().max_by(|a, b| a.1.1.total_cmp(&b.1.1)).unwrap();
        assert_eq!(most, r.chosen)
    }
    #[test]
    fn shaping_keeps_signs_and_ignores_scale() {
        assert_eq!(shape(&[0., 0.]), [0., 0.]);
        let (a, b) = (shape(&[1., -2., 30.]), shape(&[10., -20., 3000.]));
        assert_eq!(a, b);
        assert!(a[0] > 0. && a[1] < 0. && a[2] > a[0])
    }
}
