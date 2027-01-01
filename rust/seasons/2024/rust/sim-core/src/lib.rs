mod geometry;
mod teams;
pub mod math;
/// For drawing programs, always the same on every machine.
pub use libm;
pub mod traffic;
pub mod training;
pub use geometry::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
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
pub trait Data: Clone + Serialize + DeserializeOwned + Send + Sync + 'static {}
impl<T: Clone + Serialize + DeserializeOwned + Send + Sync + 'static> Data for T {}
pub trait Game: Send + Sync + Sized + 'static {
    type Robot: Data;
    type Plan: Data + PartialEq;
    type State<'a>: Match;
    const VERSION: u32;
    const STEPS: usize;
    const AUTO_STEPS: usize;
    fn start(robots: [&Self::Robot; 6], seed: u32, record: bool) -> Self::State<'_>;
    fn presets() -> Vec<Self::Robot>;
    fn project() -> Value;
    fn validate(r: &Self::Robot) -> Result<(), String>;
    fn describe(r: &Self::Robot) -> String;
    fn legal(team: [&Self::Robot; 3]) -> bool;
    fn plans() -> Vec<Self::Plan>;
    fn valid_plan(p: &Self::Plan) -> bool;
    fn mutate_plan(p: &Self::Plan, other: &Self::Plan, rng: &mut Random) -> Self::Plan;
    fn describe_plan(p: &Self::Plan) -> String;
    fn assign(r: &mut Self::Robot, p: &Self::Plan);
    fn baseline(r: &mut Self::Robot);
    fn name(r: &Self::Robot) -> &str;
    fn action_count() -> usize;
    fn mutate(r: &mut Self::Robot, donor: &Self::Robot, generation: u32, rng: &mut Random);
}
pub trait Match {
    fn decisions(&self, slot: usize) -> &[u32];
    fn step(&mut self, tick: usize);
    fn frame(&self) -> Value;
    fn observation(&self) -> [Observation; 6];
    fn score(&self) -> [i32; 2];
    fn finish(&self) -> Value;
}
#[derive(Clone, Copy, Default)]
pub struct Observation {
    pub p: V,
    pub radius: f64,
    pub docked: bool,
    pub defending: bool,
    pub progress: u64,
}
#[derive(Default, Serialize, Deserialize, Clone, Debug)]
pub struct Contacts {
    pub partner: u32,
    pub opponent: u32,
    pub slowed: u32,
    pub idle: u32,
    pub active: u32,
    pub ticks: u32,
    pub longest: u32,
}
#[derive(Default)]
struct Monitor {
    last: [Observation; 6],
    still: [u32; 6],
    moving: [u32; 6],
    gap: [u32; 6],
    stats: Contacts,
}
impl Monitor {
    fn sample(&mut self, now: [Observation; 6]) {
        let s = &mut self.stats;
        for (i, b) in now.iter().enumerate() {
            let (mut partner, mut opponent, mut free) = (false, false, false);
            for (j, o) in now.iter().enumerate() {
                if i == j || b.docked && o.docked || b.p.dist(o.p) >= b.radius + o.radius + 0.03 {
                    continue;
                }
                if i / 3 == j / 3 {
                    partner = true
                } else {
                    opponent = true;
                    free |= !b.defending && !o.defending
                }
            }
            let d = self.last[i].p.dist(b.p);
            s.ticks += 1;
            s.partner += partner as u32;
            s.opponent += opponent as u32;
            s.slowed += ((partner || free) && d < 0.1) as u32;
            let result = b.progress != self.last[i].progress;
            let excluded = b.docked || b.defending;
            if !excluded {
                s.active += 1
            }
            self.gap[i] += 1;
            s.longest = s.longest.max(self.gap[i]);
            if result || excluded {
                self.gap[i] = 0
            }
            if !excluded && !result && d < 0.02 {
                self.still[i] += 1;
                self.moving[i] = 0
            } else if result || excluded || self.moving[i] >= 5 {
                if !result && self.still[i] >= 5 {
                    s.idle += self.still[i]
                }
                self.still[i] = 0;
                self.moving[i] = 0
            } else {
                self.moving[i] += 1
            }
        }
        self.last = now;
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Train,
    Summary,
    Contact,
    Replay,
    Auto,
}
pub struct Outcome {
    pub score: [i32; 2],
    pub data: Value,
    pub contacts: Contacts,
}
pub fn play<G: Game>(robots: [&G::Robot; 6], seed: u32, mode: Mode) -> Outcome {
    let recording = matches!(mode, Mode::Auto | Mode::Replay);
    let mut state = G::start(robots, seed, recording);
    let mut frames = Vec::new();
    let mut monitor = Monitor::default();
    if recording {
        frames.push(state.frame())
    }
    let steps = if mode == Mode::Auto {
        G::AUTO_STEPS
    } else {
        G::STEPS
    };
    for tick in 0..steps {
        state.step(tick);
        if tick % 2 == 1 {
            if recording {
                frames.push(state.frame())
            }
            if mode == Mode::Contact {
                if tick + 1 == G::AUTO_STEPS {
                    monitor.last = state.observation()
                } else if tick >= G::AUTO_STEPS && tick < steps - 60 {
                    monitor.sample(state.observation())
                }
            }
        }
    }
    for n in monitor.still {
        if n >= 5 {
            monitor.stats.idle += n
        }
    }
    let mut data = if mode == Mode::Train {
        Value::Null
    } else {
        state.finish()
    };
    if recording {
        data["frames"] = Value::Array(frames)
    }
    Outcome {
        score: state.score(),
        data,
        contacts: monitor.stats,
    }
}
pub mod discovery;
