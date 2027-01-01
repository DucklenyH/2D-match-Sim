//! Fingerprints of whole matches, to prove that a change of the program changes no result.
//! `bits FIRST_SEED COUNT SIDE SIDE ...` plays every side against every side, both colours, and prints one line per
//! match: a hash of every robot and note at every step, of the trace and of the statistics, then the score.
//! `bits time FIRST_SEED COUNT A B` plays without recording, on one thread, for measuring speed.
//! The physics options are read from the environment, as in `trial`. Run it in the old and the new tree and compare.
use rayon::prelude::*;
use std::fmt::Write;
use trial::{ROSTER, coach_cli, control::*, draft, play, world::*};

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
fn side(name: &str) -> Control {
    match name {
        "cycle" => Control::Manual(Style::Cycle),
        "relay" => Control::Manual(Style::Relay),
        "guard" => Control::Manual(Style::Guard),
        "dedicated" => Control::Manual(Style::Dedicated),
        _ => coach_cli::side(name).expect("side"),
    }
}
/// `{:?}` of a number names exactly one bit pattern, so printed text is as strict as the bits.
fn line(red: &Control, blue: &Control, seed: u32) -> String {
    let mut w = World::new(draft(seed).map(|k| &ROSTER[k]), [red, blue], seed, true);
    let mut h = Hash(0);
    let mut look = |w: &World| {
        for b in &w.bots {
            for x in [b.b.p, b.b.vel, b.b.want] { h.add(x.x.to_bits()); h.add(x.y.to_bits()) }
            write!(h, "{:?}{:?}{:?}{}", b.job, b.stage, b.note, b.still()).unwrap()
        }
        write!(h, "{:?}{:?}{:?}", w.notes, w.bank, w.amp_end).unwrap()
    };
    while w.tick < TICKS {
        w.step();
        look(&w)
    }
    w.play();
    look(&w);
    let s = &w.stats;
    write!(h, "{:?}", w.trace).unwrap();
    write!(h, "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", s.points, s.chosen, s.done, s.hit, s.cut, s.ticks, s.idle, s.longest, s.partner, s.opponent).unwrap();
    write!(h, "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", s.fouls, s.windows, s.theft, s.passes_got, s.relays, s.amp, s.climb, s.trap, s.pass_orders, s.passes).unwrap();
    let t = &w.press.tally;
    write!(h, "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", t.delay, t.midfield, t.trips, t.contact, t.encounters, t.worst_trip, t.defending, t.passes, t.touched, t.releases).unwrap();
    format!("{:016x} {:?}", h.0, w.score())
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (time, a) = if a[0] == "time" { (true, &a[1..]) } else { (false, &a[..]) };
    let (first, n): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    assert!(first + n <= 900_000, "seeds from 900000 are kept for final tests");
    let sides: Vec<Control> = a[2..].iter().map(|s| side(s)).collect();
    if time {
        let sum: f64 = (first..first + n).map(|s| play::pair(&sides[0], &sides[1], s)).sum();
        return println!("{sum:?}");
    }
    let lines: Vec<String> = (first..first + n).into_par_iter().map(|s| {
        let mut out = String::new();
        for (i, p) in sides.iter().enumerate() {
            for (j, q) in sides.iter().enumerate() {
                // The training callback itself, once per fixture.
                let m = if (i, j) == (0, 1) { play::pair(p, q, s) } else { 0. };
                writeln!(out, "{s} {} {} {} {:016x}", a[2 + i], a[2 + j], line(p, q, s), m.to_bits()).unwrap()
            }
        }
        out
    }).collect();
    print!("{}", lines.concat())
}
