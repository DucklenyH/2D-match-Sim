//! Fingerprints of whole matches, to prove that a change of the program changes no result.
//! `bits FIRST_SEED COUNT SIDE SIDE ...` plays every side against every side, both colours, and prints one line per
//! match: a hash of every robot and all fuel at every step, of the log and of the statistics, then the score.
//! `bits time FIRST_SEED COUNT A B` plays without recording, on one thread, for measuring speed.
//! The physics options are read from the environment, as in `trial coach`. Run it in the old and the new tree and compare.
use rayon::prelude::*;
use std::fmt::Write;
use trial::{coach_cli, decide::Brain, field::*, study::*, world::*};

struct Hash(u64);
impl Write for Hash {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() { self.add(b as u64) }
        Ok(())
    }
}
impl Hash {
    fn add(&mut self, x: u64) {
        self.0 = (self.0 ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 ^= self.0 >> 29
    }
}
fn side(name: &str) -> Brain {
    // The single rows of a joint coach, deciding robot by robot.
    if let Some(name) = name.strip_prefix("solo=") {
        let Some(Brain::JointCoach { policy, .. }) = coach_cli::side(name) else { panic!("{name}: not a joint coach") };
        return Brain::Coach(policy.rows(&std::array::from_fn::<_, ACTIONS, _>(|k| k)));
    }
    match name {
        "manual" => Brain::Manual { passes: true },
        "carry" => Brain::Manual { passes: false },
        "mark" => Brain::Forced(MARK),
        _ => coach_cli::side(name).expect("side"),
    }
}
/// `{:?}` of a number names exactly one bit pattern, so printed text is as strict as the bits.
fn line(red: &Brain, blue: &Brain, seed: u32, physics: &Physics) -> String {
    let mut w = World::new(lineup(seed), seed, physics.clone());
    w.log = Some(vec![]);
    let mut h = Hash(0);
    for tick in 0..(FINAL / DT).round() as usize {
        w.step(tick, [red, blue]);
        for b in &w.bots {
            for x in [b.b.p, b.b.vel, b.b.want, b.dir] { h.add(x.x.to_bits()); h.add(x.y.to_bits()) }
            for x in [b.b.pace, b.aim, b.shots, b.gulp, b.decide] { h.add(x.to_bits()) }
            h.add(b.choice_rng.0 as u64);
            h.add(b.rng.0 as u64);
            write!(h, "{:?}{:?}{:?}", b.choice, b.tower, b.load).unwrap()
        }
        for b in &w.balls {
            for x in [b.p.x, b.p.y, b.vel.x, b.vel.y, b.free] { h.add(x.to_bits()) }
            h.add(match b.st { St::Floor => 1, St::Held(i) => 2 + i as u64, St::Air { land, .. } => land.to_bits(), St::Hub { out, .. } => !out.to_bits(), St::Chute(s) => 10 + s as u64 });
        }
        write!(h, "{:?}{:?}{:?}{:?}", w.score, w.count, w.zone_stock, w.busy).unwrap()
    }
    w.finish();
    write!(h, "{:?}{:?}{}", w.stats, w.deeds, serde_json::to_string(&w.log).unwrap()).unwrap();
    format!("{:016x} {:?}", h.0, w.score)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (time, a) = if a[0] == "time" { (true, &a[1..]) } else { (false, &a[..]) };
    let (first, n): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    assert!(first + n <= 900_000, "seeds from 900000 are kept for final tests");
    let sides: Vec<Brain> = a[2..].iter().map(|s| side(s)).collect();
    let physics = Physics::from_env();
    if time {
        let sum: f64 = (first..first + n).map(|s| margin(&sides[0], &sides[1], s, &physics)).sum();
        return println!("{sum:?}");
    }
    let lines: Vec<String> = (first..first + n).into_par_iter().map(|s| {
        let mut out = String::new();
        for (i, p) in sides.iter().enumerate() {
            for (j, q) in sides.iter().enumerate() {
                // The training callback itself, once per fixture.
                let m = if (i, j) == (0, 1) { margin(p, q, s, &physics) } else { 0. };
                writeln!(out, "{s} {} {} {} {:016x}", a[2 + i], a[2 + j], line(p, q, s, &physics), m.to_bits()).unwrap()
            }
        }
        out
    }).collect();
    print!("{}", lines.concat())
}
