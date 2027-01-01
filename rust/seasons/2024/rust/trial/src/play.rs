//! Whole matches and colour-swapped margins.
use crate::{ROSTER, control::*, draft, world::*};

pub fn game<'a>(red: &'a Control, blue: &'a Control, seed: u32, trace: bool) -> World<'a> {
    let d = draft(seed);
    let mut w = World::new(d.map(|k| &ROSTER[k]), [red, blue], seed, trace);
    w.play();
    w
}
/// Both seats of one fixture; candidate margin averaged over the swap.
pub fn pair(a: &Control, b: &Control, seed: u32) -> f64 {
    let x = game(a, b, seed, false).score();
    let y = game(b, a, seed, false).score();
    (x[0] - x[1] + y[1] - y[0]) / 2.
}
pub fn interval(m: &[f64]) -> (f64, f64) {
    let n = m.len() as f64;
    let mean = m.iter().sum::<f64>() / n;
    let sd = (m.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.)).sqrt();
    (mean, 1.96 * sd / n.sqrt())
}
