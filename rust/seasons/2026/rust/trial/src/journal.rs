//! Every finished call of a training run, so that a stopped run continues and ends exactly as if it had not stopped.
//! The search is deterministic: a restarted run asks the same questions and passes over the answered ones.
use serde_json::Value;
use sim_core::discovery::Policy;
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Mutex, atomic::{AtomicUsize, Ordering::Relaxed}},
};

/// Key and margin, eight bytes each.
const RECORD: usize = 16;
/// About this many old answers are played again, spread over the journal.
const REPLAYS: usize = 32;

pub struct Journal {
    known: HashMap<u64, f64>,
    file: Mutex<File>,
    path: PathBuf,
    used: AtomicUsize,
    /// Most calls that the search makes before it needs all their answers.
    batch: usize,
}
fn key(p: &Policy, q: &Policy, seed: u32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ seed as u64;
    for w in p.weights().iter().chain(q.weights()) {
        h = (h ^ w.to_bits()).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 29
    }
    h
}
impl Journal {
    /// Opens `OUT.journal`, or continues it if `OUT.journal.json` describes the same run in every point of `about`.
    pub fn open(out: &Path, about: &Value, batch: usize) -> Self {
        let (path, note) = (out.with_extension("journal"), out.with_extension("journal.json"));
        if note.exists() {
            let old: Value = serde_json::from_slice(&fs::read(&note).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", note.display()));
            let (old, new) = (old.as_object().expect("journal description"), about.as_object().unwrap());
            let mut other: Vec<&String> = old.keys().chain(new.keys()).filter(|k| old.get(*k) != new.get(*k)).collect();
            other.sort();
            other.dedup();
            assert!(other.is_empty(), "{} belongs to another run. Different: {other:?}", path.display());
        } else {
            assert!(!path.exists(), "{} has no description", path.display());
            let part = out.with_extension("journal.part");
            fs::write(&part, serde_json::to_string_pretty(about).unwrap()).unwrap();
            fs::rename(part, &note).unwrap()
        }
        let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path).unwrap();
        file.try_lock().unwrap_or_else(|e| panic!("{} is in use by another run: {e}", path.display()));
        let mut bytes = vec![];
        file.read_to_end(&mut bytes).unwrap();
        let whole = bytes.len() / RECORD * RECORD;
        // A killed process may leave part of a record.
        if whole < bytes.len() {
            file.set_len(whole as u64).unwrap()
        }
        file.seek(SeekFrom::End(0)).unwrap();
        let word = |r: &[u8]| u64::from_le_bytes(r.try_into().unwrap());
        let known = bytes[..whole].chunks_exact(RECORD).map(|r| (word(&r[..8]), f64::from_bits(word(&r[8..])))).collect();
        Self { known, file: Mutex::new(file), path, used: AtomicUsize::new(0), batch }
    }
    /// The margin from the journal, or from `play` and then written down.
    pub fn margin(&self, p: &Policy, q: &Policy, seed: u32, play: impl Fn() -> f64) -> f64 {
        let k = key(p, q, seed);
        if let Some(&m) = self.known.get(&k) {
            if self.used.fetch_add(1, Relaxed) % self.known.len().div_ceil(REPLAYS) == 0 {
                assert_eq!(m, play(), "{} does not match this program", self.path.display())
            }
            return m;
        }
        // Only the batch in which a run stopped can be partly answered.
        let left = self.known.len().saturating_sub(self.used.load(Relaxed));
        assert!(left <= self.batch, "{} does not match this program: the search asks for other matches", self.path.display());
        let m = play();
        let mut record = [0; RECORD];
        record[..8].copy_from_slice(&k.to_le_bytes());
        record[8..].copy_from_slice(&m.to_bits().to_le_bytes());
        self.file.lock().unwrap().write_all(&record).unwrap();
        m
    }
    pub fn resumed(&self) -> usize {
        self.used.load(Relaxed)
    }
}

/// FIPS 180-4, so that `Get-FileHash` can confirm a source file.
pub(crate) fn sha256(data: &[u8]) -> String {
    let primes = || (2u32..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0));
    // First 32 bits of the fraction of a root, from integers: the floor of root(n) * 2^32.
    let root = |n: u32, power: u32| {
        let (mut lo, mut hi) = (0u128, 1u128 << 37);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            // Cubes of 37-bit numbers fit in 128 bits.
            if mid.pow(power) <= (n as u128) << (32 * power) { lo = mid } else { hi = mid }
        }
        lo as u32
    };
    let k: Vec<u32> = primes().take(64).map(|n| root(n, 3)).collect();
    let mut h: Vec<u32> = primes().take(8).map(|n| root(n, 2)).collect();
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 { m.push(0) }
    m.extend((data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks_exact(64) {
        let mut w: Vec<u32> = block.chunks_exact(4).map(|b| u32::from_be_bytes(b.try_into().unwrap())).collect();
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ w[i - 15] >> 3;
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ w[i - 2] >> 10;
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1))
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let t1 = v[7].wrapping_add(s1).wrapping_add(v[4] & v[5] ^ !v[4] & v[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add(v[0] & v[1] ^ v[0] & v[2] ^ v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(t2)
        }
        h.iter_mut().zip(v).for_each(|(h, v)| *h = h.wrapping_add(v))
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sim_core::discovery::{EsConfig, evolution_strategy};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn game(p: &Policy, q: &Policy, seed: u32) -> f64 {
        let x = [(seed % 7) as f64 / 7., (seed % 11) as f64 / 11.];
        let f = |p: &Policy| p.score(0, &x) - p.score(1, &x);
        ((f(p) - f(q)) * 100.).round() / 2.
    }
    fn run(out: &Path, about: &Value, seed: u32, game: impl Fn(&Policy, &Policy, u32) -> f64 + Sync) -> (Vec<Policy>, usize) {
        let c = EsConfig { duels: 8, duel_seeds: 2, pools: 4, pool_seeds: 2, snapshots: 4, ..EsConfig::for_budget(200, 0.) };
        let j = Journal::open(out, about, c.generation_cost().max(c.selection_calls()));
        let r = evolution_strategy(Policy::new(2, 2), seed, &c, |p, q, s| j.margin(p, q, s, || game(p, q, s)));
        (r.champions, j.resumed())
    }
    fn refused(f: impl FnOnce()) -> String {
        let e = catch_unwind(AssertUnwindSafe(f)).expect_err("accepted");
        e.downcast_ref::<String>().cloned().unwrap_or_default()
    }

    #[test]
    fn sha256_matches_the_standard() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn cut_runs_end_the_same_and_other_runs_are_refused() {
        let dir = std::env::temp_dir().join(format!("rebuilt-journal-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let about = json!({"seed": 5, "physics": {"contact_hit": 0.85}});
        let whole = dir.join("whole.json");
        let (champions, resumed) = run(&whole, &about, 5, game);
        assert_eq!(resumed, 0);
        let bytes = fs::read(whole.with_extension("journal")).unwrap();
        assert_eq!(bytes.len(), 200 * RECORD);
        let cut = |name: &str, len: usize| {
            let out = dir.join(name);
            fs::copy(whole.with_extension("journal.json"), out.with_extension("journal.json")).unwrap();
            fs::write(out.with_extension("journal"), &bytes[..len]).unwrap();
            out
        };
        // Before the first record, inside a record, at a generation's end, in the final selection and after the end.
        for len in [0, 5, 16 * 70 + 5, 16 * 80, 16 * 190 + 15, 16 * 200] {
            let out = cut(&format!("cut{len}.json"), len);
            let (again, resumed) = run(&out, &about, 5, game);
            assert!(again == champions && resumed >= len / RECORD, "cut at {len}");
            let after = fs::read(out.with_extension("journal")).unwrap();
            assert_eq!(after.len(), bytes.len());
            assert_eq!(after[..len / RECORD * RECORD], bytes[..len / RECORD * RECORD], "old records changed");
        }
        // Another description, another search and another game.
        let out = cut("other.json", 16 * 120);
        let other = json!({"seed": 5, "physics": {"contact_hit": 0.5}});
        assert!(refused(|| { run(&out, &other, 5, game); }).contains("physics"));
        assert!(refused(|| { run(&out, &json!({"seed": 5}), 5, game); }).contains("physics"));
        refused(|| { run(&out, &about, 6, game); });
        refused(|| { run(&out, &about, 5, |p, q, s| 2. * game(p, q, s)); });
        assert_eq!(fs::read(out.with_extension("journal")).unwrap(), bytes[..16 * 120], "a refused run wrote");
        // Two processes never share a journal.
        let held = Journal::open(&out, &about, 99);
        refused(|| { Journal::open(&out, &about, 99); });
        drop(held);
        fs::remove_dir_all(&dir).unwrap();
    }
}
