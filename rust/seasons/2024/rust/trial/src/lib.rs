pub mod climb;
pub mod coach;
pub mod coach_cli;
pub mod control;
pub mod joint;
pub mod plan;
pub mod play;
pub mod report;
pub mod rules;
pub mod pressure;
pub mod field;
pub mod world;
#[cfg(test)]
mod tests;
use serde::{Deserialize, Serialize};
use sim_core::Random;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spec {
    pub name: &'static str,
    pub speed: f64,
    pub accel: f64,
    pub tall: bool,
    pub near: f64,
    /// Distance at which half the shots go in.
    pub range: f64,
    pub aim: f64,
    pub floor: (f64, f64),
    pub source: f64,
    pub amp: (f64, f64),
    pub climb: (f64, f64),
    pub trap: f64,
    /// Pass scatter as a share of distance.
    pub scatter: f64,
}
#[rustfmt::skip]
pub const ROSTER: [Spec; 10] = [
    Spec { name: "E1 sniper",    speed: 4.5, accel: 5.4, tall: true,  near: 0.95, range: 5.6, aim: 0.45, floor: (0.20, 0.96), source: 0.8, amp: (1.3, 0.90), climb: (4.5, 0.90), trap: 0.0,  scatter: 0.05 },
    Spec { name: "E2 all-round", speed: 4.4, accel: 5.0, tall: false, near: 0.95, range: 4.4, aim: 0.50, floor: (0.20, 0.96), source: 0.8, amp: (0.8, 0.95), climb: (4.0, 0.92), trap: 0.55, scatter: 0.06 },
    Spec { name: "E3 cycler",    speed: 4.7, accel: 6.0, tall: false, near: 0.96, range: 4.6, aim: 0.35, floor: (0.15, 0.97), source: 0.7, amp: (1.5, 0.85), climb: (5.5, 0.82), trap: 0.0,  scatter: 0.06 },
    Spec { name: "E4 stage-amp", speed: 4.2, accel: 4.8, tall: true,  near: 0.94, range: 4.0, aim: 0.50, floor: (0.25, 0.95), source: 0.9, amp: (0.6, 0.96), climb: (3.2, 0.95), trap: 0.75, scatter: 0.06 },
    Spec { name: "S5 long slow", speed: 3.9, accel: 4.5, tall: true,  near: 0.94, range: 5.3, aim: 0.55, floor: (0.25, 0.94), source: 0.9, amp: (0.0, 0.00), climb: (5.0, 0.88), trap: 0.0,  scatter: 0.05 },
    Spec { name: "S6 fast near", speed: 4.5, accel: 5.5, tall: false, near: 0.95, range: 2.8, aim: 0.45, floor: (0.20, 0.95), source: 0.8, amp: (1.0, 0.94), climb: (4.5, 0.90), trap: 0.0,  scatter: 0.07 },
    Spec { name: "T7 feeder",    speed: 4.2, accel: 5.0, tall: false, near: 0.90, range: 3.0, aim: 0.60, floor: (0.30, 0.93), source: 0.7, amp: (0.0, 0.00), climb: (6.0, 0.82), trap: 0.0,  scatter: 0.045 },
    Spec { name: "T8 amp",       speed: 3.8, accel: 4.4, tall: false, near: 0.88, range: 2.8, aim: 0.80, floor: (0.35, 0.92), source: 1.0, amp: (0.75, 0.95), climb: (5.5, 0.85), trap: 0.0, scatter: 0.08 },
    Spec { name: "T9 defender",  speed: 4.3, accel: 6.0, tall: true,  near: 0.88, range: 2.8, aim: 0.80, floor: (0.40, 0.90), source: 1.3, amp: (1.6, 0.90), climb: (6.0, 0.80), trap: 0.0,  scatter: 0.08 },
    Spec { name: "T10 finisher", speed: 3.7, accel: 4.2, tall: true,  near: 0.94, range: 3.6, aim: 0.60, floor: (0.35, 0.92), source: 1.1, amp: (1.4, 0.90), climb: (4.0, 0.93), trap: 0.40, scatter: 0.07 },
];
/// Amp time and success for robots without one, when `all_amp` is on. Assumed, not measured: level with the slower
/// mechanisms of the roster (1.3 to 1.6 s, 0.85 to 0.90).
pub const ADDED_AMP: (f64, f64) = (1.4, 0.88);
/// Two from the six strong robots and one third pick per side, no robot twice.
pub fn draft(seed: u32) -> [usize; 6] {
    let mut r = Random(seed ^ 0x5bd1_e995);
    let mut strong = [0, 1, 2, 3, 4, 5];
    let mut third = [6, 7, 8, 9];
    for i in (1..6).rev() {
        strong.swap(i, r.index(i + 1))
    }
    for i in (1..4).rev() {
        third.swap(i, r.index(i + 1))
    }
    [strong[0], strong[1], third[0], strong[2], strong[3], third[1]]
}
