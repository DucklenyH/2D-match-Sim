//! Functions whose last digit differs between systems. With `TRIAL_MATH=1` both machines use the same library, so that long runs
//! stay equal bit for bit; without it the system's own functions are used, as in all older results.
use std::sync::OnceLock;

fn own() -> bool {
    static OWN: OnceLock<bool> = OnceLock::new();
    *OWN.get_or_init(|| std::env::var("TRIAL_MATH").is_ok_and(|x| x == "1"))
}
pub fn exp(x: f64) -> f64 { if own() { libm::exp(x) } else { x.exp() } }
pub fn sin(x: f64) -> f64 { if own() { libm::sin(x) } else { x.sin() } }
pub fn cos(x: f64) -> f64 { if own() { libm::cos(x) } else { x.cos() } }
pub fn atan2(y: f64, x: f64) -> f64 { if own() { libm::atan2(y, x) } else { y.atan2(x) } }
