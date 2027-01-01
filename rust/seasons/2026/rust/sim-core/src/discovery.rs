//! Outcome-only search over contextual action utilities. The world supplies
//! candidate actions and observations, never training labels or shaped rewards.
use crate::Random;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// One affine utility plus two learned hinges per primitive. Each hinge can
/// change the preference for a target conditional on a combination of inputs.
/// Rows are contiguous: bias, features, then two (gain, bias, features) blocks.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Policy {
    actions: usize,
    features: usize,
    weights: Vec<f64>,
}

impl Policy {
    pub fn new(actions: usize, features: usize) -> Self {
        assert!(actions > 0 && features > 0);
        Self {
            actions,
            features,
            weights: vec![0.; actions * (3 * features + 5)],
        }
    }

    pub fn validate(&self, actions: usize, features: usize) -> bool {
        self.actions == actions
            && self.features == features
            && actions > 0
            && features > 0
            && features
                .checked_mul(3)
                .and_then(|n| n.checked_add(5))
                .and_then(|n| n.checked_mul(actions))
                == Some(self.weights.len())
            && self.weights.iter().all(|v| v.is_finite() && v.abs() <= 8.)
    }

    /// The size alone, for checks at every decision.
    pub fn fits(&self, actions: usize, features: usize) -> bool {
        (self.actions, self.features, self.weights.len()) == (actions, features, actions * (3 * features + 5))
    }

    pub fn weights(&self) -> &[f64] {
        &self.weights
    }
    /// The given rows alone, as a smaller policy to train.
    pub fn rows(&self, rows: &[usize]) -> Self {
        let width = 3 * self.features + 5;
        let weights = rows.iter().flat_map(|r| &self.weights[r * width..(r + 1) * width]).copied().collect();
        Self { actions: rows.len(), features: self.features, weights }
    }
    /// This policy with the given rows taken from a smaller one. All other weights keep every bit.
    pub fn with_rows(&self, rows: &[usize], part: &Self) -> Self {
        assert_eq!((part.actions, part.features), (rows.len(), self.features));
        let width = 3 * self.features + 5;
        let mut p = self.clone();
        for (r, w) in rows.iter().zip(part.weights.chunks_exact(width)) {
            p.weights[r * width..(r + 1) * width].copy_from_slice(w)
        }
        p
    }

    #[inline]
    pub fn score(&self, action: usize, x: &[f64]) -> f64 {
        assert_eq!(x.len(), self.features);
        debug_assert!(x.iter().all(|v| v.is_finite()));
        let width = self.features * 3 + 5;
        let i = action * width;
        let w = &self.weights[i..i + width];
        let affine = |row: &[f64]| row[0] + row[1..].iter().zip(x).map(|(a, b)| a * b).sum::<f64>();
        let (linear, hidden) = w.split_at(1 + self.features);
        let mut value = affine(linear);
        for block in hidden.chunks_exact(self.features + 2) {
            if block[0] != 0. {
                value += block[0] * affine(&block[1..]).max(0.);
            }
        }
        value
    }

    /// `score` summed in eight lanes, for many calls per decision. It can differ from `score` by rounding,
    /// so brains with recorded results keep the original.
    #[inline]
    pub fn score_lanes(&self, action: usize, x: &[f64]) -> f64 {
        assert_eq!(x.len(), self.features);
        let width = self.features * 3 + 5;
        let i = action * width;
        let w = &self.weights[i..i + width];
        let affine = |row: &[f64]| {
            let (a, b) = (row[1..].chunks_exact(8), x.chunks_exact(8));
            let tail: f64 = a.remainder().iter().zip(b.remainder()).map(|(a, b)| a * b).sum();
            let mut lanes = [0.; 8];
            for (a, b) in a.zip(b) {
                for k in 0..8 {
                    lanes[k] += a[k] * b[k]
                }
            }
            row[0] + tail + lanes.iter().sum::<f64>()
        };
        let (linear, hidden) = w.split_at(1 + self.features);
        let mut value = affine(linear);
        for block in hidden.chunks_exact(self.features + 2) {
            if block[0] != 0. {
                value += block[0] * affine(&block[1..]).max(0.);
            }
        }
        value
    }

    /// Control for testing whether conditioning on observations helped.
    pub fn bias_only(&self) -> Self {
        let mut p = self.clone();
        for row in p.weights.chunks_exact_mut(3 * self.features + 5) {
            row[1..].fill(0.);
        }
        p
    }

    fn perturb(&self, rng: &mut Random, scale: f64, kind: usize) -> Self {
        let mut child = self.clone();
        let width = 3 * self.features + 5;
        let row = rng.index(self.actions);
        let count = match kind {
            0 => self.actions,
            1 => 1 + rng.index(self.actions.min(3)),
            _ => 1,
        };
        let divisor = (self.features as f64).sqrt();
        for k in 0..count {
            let start = ((row + k) % self.actions) * width;
            let w = &mut child.weights[start..start + width];
            let change = |v: &mut f64, s: f64, r: &mut Random| {
                let noise = (r.draw() + r.draw() + r.draw() - 1.5) * 2.;
                *v = (*v + s * scale * noise).clamp(-8., 8.);
            };
            if kind == 3 {
                let j = rng.index(1 + self.features);
                change(&mut w[j], 1., rng);
            } else {
                for (j, v) in w.iter_mut().enumerate() {
                    let gain = j == self.features + 1 || j == 2 * self.features + 3;
                    change(v, if j == 0 || gain { 0.55 } else { 1. / divisor }, rng);
                }
            }
        }
        child
    }
}

fn fixtures(rng: &mut Random, n: usize, history: &[Policy]) -> Vec<(usize, u32)> {
    (0..n)
        .map(|i| {
            let rival = match i % 4 {
                0 | 1 => history.len() - 1,
                2 => rng.index(history.len()),
                _ => 0,
            };
            rng.draw();
            (rival, rng.0 & 0x7fff_ffff)
        })
        .collect()
}

/// Each callback returns the colour-balanced margin of the first policy.
/// All contenders face identical fixtures. Only the screen winner sees a
/// fresh confirmation panel. Evaluation must be deterministic and side-effect free.
/// The result includes the founder at index 0 and the incumbent after each round.
pub fn evolve<F>(
    initial: Policy,
    seed: u32,
    generations: usize,
    population: usize,
    pairs: usize,
    evaluate: F,
) -> Vec<Policy>
where
    F: Fn(&Policy, &Policy, u32) -> f64 + Sync,
{
    assert!(population >= 2 && pairs >= 2);
    assert!(initial.validate(initial.actions, initial.features));
    let mut rng = Random(seed);
    let mut history = vec![initial];
    for generation in 0..generations {
        let parent = history.last().unwrap();
        let screen = fixtures(&mut rng, pairs, &history);
        let mut pool = Vec::with_capacity(population);
        for i in 0..population {
            let scale = [0.12, 0.35, 0.85, 1.6][rng.index(4)];
            let kind = (generation + i) % 4;
            let mut child = parent.perturb(&mut rng, scale, kind);
            if i % 5 == 4 && generation > 1 {
                let donor = &history[rng.index(history.len())];
                let width = 3 * parent.features + 5;
                let start = rng.index(parent.actions) * width;
                child.weights[start..start + width]
                    .copy_from_slice(&donor.weights[start..start + width]);
            }
            pool.push(child);
        }
        let margin = |p: &Policy, (opp, s): (usize, u32)| {
            let m = evaluate(p, &history[opp], s);
            assert!(m.is_finite());
            m
        };
        let scores: Vec<f64> = pool
            .par_iter()
            .map(|p| screen.iter().map(|&f| margin(p, f)).sum())
            .collect();
        let best = (0..population)
            .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
            .unwrap();
        let candidate = &pool[best];
        let fresh = fixtures(&mut rng, pairs * 2, &history);
        let gains: Vec<_> = fresh
            .par_iter()
            .map(|&f| margin(candidate, f) - margin(parent, f))
            .collect();
        let n = gains.len() as f64;
        let mean = gains.iter().sum::<f64>() / n;
        let se = (gains.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n * (n - 1.))).sqrt();
        let next = if mean > se { candidate } else { parent };
        history.push(next.clone());
    }
    history
}

// Copied from the shared drive coach. Everything the first run used is unchanged.
#[path = "../../../../../shared/es.rs"]
mod es;
pub use es::*;
#[path = "../../../../../shared/pairs.rs"]
mod pairs;
pub use pairs::*;
