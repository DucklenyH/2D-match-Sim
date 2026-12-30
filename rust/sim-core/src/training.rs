use super::*;
use rayon::prelude::*;
use serde_json::json;
use std::{
    array::from_fn,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
const PAIRS: usize = 36;
/// Fresh pairs a robot change must also win clearly, so that luck in the first test is not kept.
const CONFIRM: usize = 4 * PAIRS;
/// Pairs that show whether a change does anything at all, and how often to try another one if not.
const PROBE: usize = 6;
const REDRAWS: usize = 4;
const TESTS: usize = 4;
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry<R> {
    pub robot: R,
    wins: u32,
    result: Value,
}
#[derive(Clone, Serialize, Deserialize)]
struct Line<P> {
    plan: P,
    tuned: u32,
    challenged: u32,
    tries: u32,
}
#[derive(Clone, Serialize, Deserialize)]
struct Hall<R> {
    champion: u32,
    checks: u32,
    matches: u64,
    promotions: Vec<u32>,
    last: Value,
    members: Vec<Vec<R>>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Run<R, P> {
    pub id: String,
    version: u32,
    pub generation: u32,
    pub matches: u64,
    start: u64,
    pub stage: usize,
    entries: Vec<Entry<R>>,
    lines: Vec<Line<P>>,
    standard: P,
    current: usize,
    tried: u32,
    accepted: u32,
    progress: Value,
    last: Value,
    hall: Option<Hall<R>>,
    saved: u64,
}
pub type Training<G> = Run<<G as Game>::Robot, <G as Game>::Plan>;
#[derive(Clone, Copy)]
struct Trial {
    ids: [usize; 6],
    slot: usize,
    seed: u32,
}
struct ResultRow {
    score: [i32; 2],
    margin: i32,
    actions: Vec<u32>,
}
struct Gain {
    mean: f64,
    se: f64,
    improved: usize,
}
impl Gain {
    fn passes(&self, z: f64) -> bool {
        self.mean > 0. && self.mean >= z * self.se
    }
}
fn measure(rows: &[ResultRow]) -> Gain {
    let mut sum = 0.;
    let mut squares = 0.;
    let mut improved = 0;
    for pair in rows.as_chunks::<2>().0 {
        let d = (pair[1].margin - pair[0].margin) as f64;
        sum += d;
        squares += d * d;
        improved += usize::from(d > 0.)
    }
    let n = (rows.len() / 2) as f64;
    let mean = sum / n;
    Gain {
        mean,
        se: ((squares / n - mean * mean).max(0.) / (n - 1.)).sqrt(),
        improved,
    }
}
fn draft<G: Game>(
    pool: &[G::Robot],
    fixed: Option<(usize, usize)>,
    rng: &mut Random,
) -> Result<[usize; 6], String> {
    for _ in 0..1000 {
        let mut bag = [0usize; 32];
        let mut left = 0;
        let ids = from_fn(|i| {
            if let Some((slot, id)) = fixed
                && i == slot
            {
                return id;
            }
            if left == 0 {
                for j in 0..pool.len() {
                    if pool.len() == 1 || !fixed.is_some_and(|(_, id)| id == j) {
                        bag[left] = j;
                        left += 1
                    }
                }
            }
            let k = rng.index(left);
            left -= 1;
            bag.swap(k, left);
            bag[left]
        });
        if [0, 3]
            .iter()
            .all(|&s| G::legal(from_fn(|k| &pool[ids[s + k]])))
        {
            return Ok(ids);
        }
    }
    Err("Roster cannot form two legal alliances for every challenger".into())
}
fn evaluate<G: Game>(rs: [&G::Robot; 6], trial: Trial, collect: bool) -> ResultRow {
    let mut game = G::start(rs, trial.seed, false);
    for tick in 0..G::STEPS {
        game.step(tick)
    }
    let score = game.score();
    let s = trial.slot / 3;
    ResultRow {
        score,
        margin: score[s] - score[1 - s],
        actions: if collect {
            game.decisions(trial.slot).to_vec()
        } else {
            vec![]
        },
    }
}
fn planned<G: Game>(pool: &[G::Robot], plan: &G::Plan) -> Vec<G::Robot> {
    let mut team = pool.to_vec();
    for r in &mut team {
        G::assign(r, plan)
    }
    team
}
fn write(path: &Path, v: &impl Serialize) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    let bytes = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    fs::write(&tmp, bytes)
        .and_then(|_| fs::rename(&tmp, path))
        .map_err(|e| e.to_string())
}
impl<R: Data, P: Data + PartialEq> Run<R, P> {
    pub fn new<G: Game<Robot = R, Plan = P>>(robots: Vec<R>, hall: bool) -> Result<Self, String> {
        if !(1..=32).contains(&robots.len()) {
            return Err("Choose 1–32 robots".into());
        }
        let mut rng = Random(7);
        for (k, r) in robots.iter().enumerate() {
            G::validate(r)?;
            draft::<G>(&robots, Some((k % 6, k)), &mut rng)?;
        }
        let mut plans = G::plans();
        if plans.is_empty() || plans.iter().any(|p| !G::valid_plan(p)) {
            return Err("Invalid starting plans".into());
        }
        let standard = plans[0].clone();
        let roster = planned::<G>(&robots, &standard);
        for _ in 0..20 {
            let candidate = G::mutate_plan(&plans[rng.index(plans.len())], &standard, &mut rng);
            if G::valid_plan(&candidate) && !plans.contains(&candidate) {
                plans.push(candidate);
                break;
            }
        }
        Ok(Self {
            id: format!("{}-{}", G::VERSION, now()),
            version: G::VERSION,
            generation: 0,
            matches: 0,
            start: 0,
            stage: 0,
            entries: roster
                .iter()
                .cloned()
                .map(|robot| Entry {
                    robot,
                    wins: 0,
                    result: Value::Null,
                })
                .collect(),
            lines: plans
                .into_iter()
                .map(|plan| Line {
                    plan,
                    tuned: 0,
                    challenged: 0,
                    tries: 0,
                })
                .collect(),
            standard,
            current: 0,
            tried: 0,
            accepted: 0,
            progress: Value::Null,
            last: Value::Null,
            hall: hall.then(|| Hall {
                champion: 0,
                checks: 0,
                matches: 0,
                promotions: vec![],
                last: Value::Null,
                members: vec![roster],
            }),
            saved: now(),
        })
    }
    pub fn roster(&self) -> Vec<R> {
        self.entries.iter().map(|e| e.robot.clone()).collect()
    }
    pub fn total(&self) -> u64 {
        self.matches + self.hall.as_ref().map_or(0, |h| h.matches)
    }
    pub fn load<G: Game<Robot = R, Plan = P>>(root: &Path) -> Result<Self, String> {
        let state: Self = serde_json::from_slice(
            &fs::read(root.join("checkpoint.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        if state.version != G::VERSION
            || state.current >= state.lines.len()
            || !(1..=32).contains(&state.entries.len())
            || state.stage >= state.entries.len() + TESTS
            || !state.id.chars().all(|c| c == '-' || c.is_ascii_digit())
        {
            return Err("Invalid training checkpoint".into());
        }
        for e in &state.entries {
            G::validate(&e.robot)?
        }
        if let Some(h) = &state.hall {
            if h.members.is_empty() || h.members.iter().any(|m| m.len() != state.entries.len()) {
                return Err("Invalid Hall checkpoint".into());
            }
            for r in h.members.iter().flatten() {
                G::validate(r)?
            }
        }
        Ok(state)
    }
    pub fn save(&mut self, root: &Path) -> Result<(), String> {
        let folder = root.join(&self.id);
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        self.saved = now();
        if self.stage == 0 {
            write(
                &folder.join(format!("{}.json", self.generation)),
                &json!({"id":self.id,"generation":self.generation,"robots":self.roster()}),
            )?
        }
        write(&root.join("checkpoint.json"), self)
    }
    pub fn status<G: Game<Robot = R, Plan = P>>(&self, running: bool) -> Value {
        let hall=self.hall.as_ref().map(|h|json!({"checks":h.checks,"matches":h.matches,"champion":h.champion,"last":h.last,"promotions":h.promotions}));
        let progress = self.matches - self.start;
        json!({"id":self.id,"running":running,"matches":self.matches,"savedAt":self.saved,"generation":self.generation,
 "generations":(0..=self.generation).collect::<Vec<_>>(),"entries":self.entries,"last":self.last,"trials":PAIRS,"progress":progress,
 "perGeneration":progress+((self.entries.len()+TESTS-self.stage)*2*PAIRS)as u64,"perGenerationIsMinimum":true,
 "plans":{"current":{"description":G::describe_plan(&self.lines[self.current].plan)},"stats":{"tried":self.tried,"accepted":self.accepted},"progress":self.progress},"hall":hall})
    }
    fn rivals<'a>(&'a self, trial: usize, seed: u32, pool: &'a [R], default: &'a [R]) -> &'a [R] {
        let phase = trial % 6;
        if let Some(h) = &self.hall {
            match phase {
                0 | 1 => pool,
                2 => default,
                3 => &h.members[0],
                4 => h.members.last().unwrap(),
                _ => &h.members[seed as usize % h.members.len()],
            }
        } else if phase >= 3 {
            default
        } else {
            pool
        }
    }
    fn solo<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &[R],
        default: &[R],
        rng: &mut Random,
    ) -> Result<(), String> {
        let index = self.stage;
        let revive = self.hall.is_some() && (self.generation as usize + index) % 7 == 0;
        let mut candidate;
        let mut rows;
        let mut draws = 0;
        loop {
            candidate = pool[index].clone();
            if let Some(h) = &self.hall
                && revive
            {
                candidate = h.members.last().unwrap()[index].clone()
            } else {
                let donor = (index + 1 + rng.index((pool.len() - 1).max(1))) % pool.len();
                G::mutate(&mut candidate, &pool[donor], self.generation, rng)
            }
            G::assign(&mut candidate, &self.lines[self.current].plan);
            draws += 1;
            rows = self.compare::<G>(pool, default, rng, &candidate, PROBE)?;
            let idle = rows
                .as_chunks::<2>()
                .0
                .iter()
                .all(|[a, b]| a.score == b.score && a.actions == b.actions);
            if !idle || revive || draws > REDRAWS {
                break;
            }
        }
        rows.extend(self.compare::<G>(pool, default, rng, &candidate, PAIRS - PROBE)?);
        let mut gain = measure(&rows);
        let mut promoted = gain.passes(1.);
        if promoted {
            rows = self.compare::<G>(pool, default, rng, &candidate, CONFIRM)?;
            gain = measure(&rows);
            promoted = gain.passes(1.64)
        }
        let mut actions = vec![0u32; G::action_count()];
        for row in rows.iter().skip(promoted as usize).step_by(2) {
            for (a, n) in actions.iter_mut().zip(&row.actions) {
                *a += n
            }
        }
        let e = &mut self.entries[index];
        if promoted {
            e.robot = candidate;
            e.wins += 1
        }
        e.result = json!({"promoted":promoted,"margin":gain.mean,"trials":rows.len() / 2,"improved":gain.improved,"actions":actions});
        let [red, blue] = rows.last().unwrap().score;
        self.last = json!({"name":G::name(&e.robot),"red":red,"blue":blue});
        Ok(())
    }
    /// Play `count` pairs with fresh seeds: the robot as it is, then the changed one in its place.
    fn compare<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &[R],
        default: &[R],
        rng: &mut Random,
        candidate: &R,
        count: usize,
    ) -> Result<Vec<ResultRow>, String> {
        let index = self.stage;
        let mut trials = Vec::with_capacity(count);
        for k in 0..count {
            let slot = 3 * ((self.generation as usize + index + k) % 2) + (index + k) % 3;
            trials.push(Trial {
                slot,
                ids: draft::<G>(pool, Some((slot, index)), rng)?,
                seed: rng.0 >> 1,
            })
        }
        // Indexed parallel iteration preserves the baseline/challenger order.
        let rows: Vec<_> = (0..2 * count)
            .into_par_iter()
            .map(|n| {
                let t = trials[n / 2];
                let rival = self.rivals(n / 2, t.seed, pool, default);
                let team = from_fn(|k| {
                    if k == t.slot && n % 2 == 1 {
                        candidate
                    } else if k / 3 != t.slot / 3 {
                        &rival[t.ids[k]]
                    } else {
                        &pool[t.ids[k]]
                    }
                });
                evaluate::<G>(team, t, true)
            })
            .collect();
        self.matches += rows.len() as u64;
        Ok(rows)
    }
    fn test_plans<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &[R],
        default: &[R],
        rng: &mut Random,
        plans: [&P; 2],
        count: usize,
    ) -> Result<Gain, String> {
        let arms = plans.map(|p| planned::<G>(pool, p));
        let other = planned::<G>(pool, &self.lines[rng.index(self.lines.len())].plan);
        let standard = planned::<G>(pool, &self.standard);
        let mut trials = Vec::with_capacity(count);
        for k in 0..count {
            trials.push(Trial {
                slot: 3 * ((k + k / 6) % 2),
                ids: draft::<G>(pool, None, rng)?,
                seed: rng.0 >> 1,
            })
        }
        let rows: Vec<_> = (0..count * 2)
            .into_par_iter()
            .map(|n| {
                let k = n / 2;
                let t = trials[k];
                let rivals = match k % 6 {
                    1 => default,
                    4 | 5 if self.hall.is_some() => self.rivals(k, t.seed, pool, default),
                    4 => &standard,
                    2 | 5 => &other,
                    _ => pool,
                };
                evaluate::<G>(
                    from_fn(|j| {
                        if j / 3 == t.slot / 3 {
                            &arms[n % 2][t.ids[j]]
                        } else {
                            &rivals[t.ids[j]]
                        }
                    }),
                    t,
                    false,
                )
            })
            .collect();
        self.matches += rows.len() as u64;
        let [red, blue] = rows.last().unwrap().score;
        self.last = json!({"name":"Alliance plan","red":red,"blue":blue});
        Ok(measure(&rows))
    }
    fn plan<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &[R],
        default: &[R],
        rng: &mut Random,
    ) -> Result<(), String> {
        let turn = self.tried % 4;
        let rival = (0..self.lines.len())
            .filter(|&i| i != self.current && (turn != 3 || self.lines[i].tries < 8))
            .min_by_key(|&i| {
                if turn == 0 {
                    self.lines[i].challenged
                } else {
                    self.lines[i].tuned
                }
            });
        let challenge = turn == 0 && rival.is_some();
        let line = if turn == 1 {
            self.current
        } else {
            rival.unwrap_or(self.current)
        };
        let base = self.lines[if challenge { self.current } else { line }]
            .plan
            .clone();
        let mut next = self.lines[line].plan.clone();
        if !challenge {
            for _ in 0..20 {
                let p = G::mutate_plan(&base, &self.lines[rng.index(self.lines.len())].plan, rng);
                if G::valid_plan(&p) && self.lines.iter().all(|l| l.plan != p) {
                    next = p;
                    break;
                }
            }
        }
        let screen = self.test_plans::<G>(pool, default, rng, [&base, &next], PAIRS)?;
        let accepted = screen.passes(1.)
            && self
                .test_plans::<G>(pool, default, rng, [&base, &next], 2 * PAIRS)?
                .passes(1.64);
        self.tried += 1;
        if challenge {
            self.lines[line].challenged = self.tried
        } else {
            self.lines[line].tuned = self.tried;
            self.lines[line].tries += 1
        }
        if accepted {
            self.accepted += 1;
            if challenge {
                self.current = line
            } else {
                self.lines[line].plan = next.clone();
                self.lines[line].challenged = 0
            }
            if line == self.current {
                for e in &mut self.entries {
                    G::assign(&mut e.robot, &next)
                }
                self.progress = Value::Null;
                if next != self.standard {
                    let standard = self.standard.clone();
                    let new_pool = self.roster();
                    let gain = self.test_plans::<G>(
                        &new_pool,
                        default,
                        rng,
                        [&standard, &next],
                        2 * PAIRS,
                    )?;
                    self.progress = json!({"mean":gain.mean,"se":gain.se})
                }
            }
        }
        Ok(())
    }
    fn hall<G: Game<Robot = R, Plan = P>>(&mut self, rng: &mut Random) -> Result<(), String> {
        let pool = self.roster();
        let Some(h) = &mut self.hall else {
            return Ok(());
        };
        let champ = h.members.last().unwrap();
        let mut rounds = vec![];
        for round in 0..60 {
            let ids = draft::<G>(&pool, Some((0, round % pool.len())), rng)?;
            rounds.push((ids, rng.0 >> 1))
        }
        let margins: Vec<_> = (0..120)
            .into_par_iter()
            .map(|n| {
                let (ids, seed) = rounds[n / 2];
                let side = n % 2;
                let score = play::<G>(
                    from_fn(|i| {
                        if i / 3 == side {
                            &pool[ids[i % 3]]
                        } else {
                            &champ[ids[i % 3]]
                        }
                    }),
                    seed,
                    Mode::Train,
                )
                .score;
                score[side] - score[1 - side]
            })
            .collect();
        let wins = margins.iter().filter(|&&x| x > 0).count();
        let losses = margins.iter().filter(|&&x| x < 0).count();
        let margin = margins.iter().sum::<i32>() as f64 / 120.;
        let promoted = wins >= 66 && margin > 0.;
        h.checks += 1;
        h.matches += 120;
        h.last = json!({"generation":self.generation,"opponent":h.champion,"wins":wins,"losses":losses,"games":120,"margin":margin,"promoted":promoted});
        if promoted {
            h.champion = self.generation;
            h.promotions.push(self.generation);
            h.members.push(pool);
            if h.members.len() > 6 {
                h.members.remove(1);
            }
        }
        Ok(())
    }
    /// Finish one challenger, including any fresh-seed confirmation and audit.
    /// Every boundary can be checkpointed without serializing worker state.
    pub fn advance<G: Game<Robot = R, Plan = P>>(&mut self) -> Result<(), String> {
        let mut rng = Random(
            (self.generation.wrapping_mul(64) + self.stage as u32 + 1).wrapping_mul(0x9e3779b9),
        );
        let pool = self.roster();
        let mut default = planned::<G>(&pool, &self.standard);
        for r in &mut default {
            G::baseline(r)
        }
        if self.stage < pool.len() {
            self.solo::<G>(&pool, &default, &mut rng)?
        } else {
            self.plan::<G>(&pool, &default, &mut rng)?
        }
        self.stage += 1;
        if self.stage == pool.len() + TESTS {
            self.stage = 0;
            self.generation += 1;
            self.start = self.matches;
            if self.generation % 10 == 0 {
                self.hall::<G>(&mut rng)?
            }
        }
        Ok(())
    }
}
