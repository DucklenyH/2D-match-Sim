//! Minimal headless simulation support shared by the drive coach trials.
mod geometry;
pub use geometry::*;
pub mod traffic;
pub mod discovery;

#[derive(Clone, Copy, Default)]
pub struct Random(pub u32);
impl Random {
    pub fn draw(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let seed = self.0;
        let mut x = (seed ^ (seed >> 15)).wrapping_mul(seed | 1);
        x ^= x.wrapping_add((x ^ (x >> 7)).wrapping_mul(x | 61));
        (x ^ (x >> 14)) as f64 / 4294967296.
    }
    pub fn index(&mut self, n: usize) -> usize {
        (self.draw() * n as f64) as usize
    }
}
