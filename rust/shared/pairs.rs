//! One row of a joint policy, prepared for the many pairs of one decision and evaluated for four of them at a time. The
//! values are those of `score_lanes`, bit for bit: every sum is taken in the same order, only terms known to be zero are
//! left out and products shared by all pairs are reused.
use super::Policy;

/// Pairs valued at once.
pub const WIDE: usize = 4;
pub type Wide = [f64; WIDE];

/// The inputs start with the partner's job (one-hot). `M` groups of eight, the last of them before the shared inputs,
/// hold everything that differs from pair to pair. A job inside these groups is left zero there.
pub struct PairRow<'a, const M: usize> {
    parts: [Part<'a, M>; 3],
}
struct Part<'a, const M: usize> {
    gain: f64,
    /// Bias and the shared inputs after the last full group.
    head: f64,
    weights: &'a [f64],
    groups: &'a [[f64; 8]; M],
    /// Products of the shared group.
    last: [f64; 8],
}
/// Where the eight sums of each part start: at the weight of the partner's job.
pub type Start = [[Wide; 8]; 3];
impl Policy {
    /// `shared`: the last inputs, equal for all pairs, from eight to fifteen of them.
    pub fn pair_row<const M: usize>(&self, action: usize, shared: &[f64]) -> PairRow<'_, M> {
        let (f, own) = (self.features, self.features - shared.len());
        assert!(own % 8 == 0 && (8..16).contains(&shared.len()));
        let row = &self.weights[action * (3 * f + 5)..(action + 1) * (3 * f + 5)];
        PairRow { parts: std::array::from_fn(|k| {
            // Bias and inputs, then twice gain, bias and inputs.
            let at = if k == 0 { 0 } else { 2 + f + (k - 1) * (f + 2) };
            let gain = if k == 0 { 1. } else { row[at - 1] };
            let (weights, last) = row[at + 1..at + 1 + f].split_at(own);
            let groups = weights.as_chunks::<8>().0;
            let rest: f64 = last[8..].iter().zip(&shared[8..]).map(|(a, b)| a * b).sum();
            Part { gain, head: row[at] + rest, weights, groups: groups[own / 8 - M..].try_into().unwrap(), last: std::array::from_fn(|i| last[i] * shared[i]) }
        }) }
    }
}
impl<const M: usize> PairRow<'_, M> {
    pub fn start(&self, jobs: &[usize; WIDE], out: &mut Start) {
        for (part, lanes) in self.parts.iter().zip(out) {
            *lanes = [[0.; WIDE]; 8];
            for (n, &job) in jobs.iter().enumerate() { lanes[job % 8][n] += part.weights[job] }
        }
    }
    #[inline]
    pub fn score(&self, start: &Start, x: &[[Wide; 8]; M]) -> Wide {
        let affine = |p: usize| {
            let (part, start) = (&self.parts[p], &start[p]);
            let mut sum = [-0.; WIDE];
            for k in 0..8 {
                let mut lane = start[k];
                for g in 0..M {
                    for n in 0..WIDE { lane[n] += part.groups[g][k] * x[g][k][n] }
                }
                for n in 0..WIDE { sum[n] += lane[n] + part.last[k] }
            }
            sum.map(|s| part.head + s)
        };
        let mut value = affine(0);
        for p in 1..3 {
            let gain = self.parts[p].gain;
            if gain != 0. {
                let hinge = affine(p);
                for n in 0..WIDE { value[n] += gain * hinge[n].max(0.) }
            }
        }
        value
    }
}
