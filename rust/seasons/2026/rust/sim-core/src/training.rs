use super::*;
pub use crate::teams::Team;
use crate::teams::{BLOCK, Fit};
use rayon::prelude::*;
use serde_json::json;
use std::{
    array::from_fn,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64
}
const PAIRS: usize = 36;
/// Fresh pairs a robot change must also win clearly, so that luck in the first test is not kept.
const CONFIRM: usize = 4 * PAIRS;
/// Pairs that show whether a change does anything at all, and how often to try another one if not.
const PROBE: usize = 6;
const REDRAWS: usize = 4;
/// Stages of a generation after the robots: changed plans, then matches that find out which plan suits which alliance.
const TESTS: usize = 4;
const FITS: usize = 4;
/// Plans that are kept. A new one then replaces the one that no alliance plays or comes close to playing.
const PLANS: usize = 24;
/// The form of the checkpoint.
const FORMAT: u32 = 2;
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
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(bound = "R: Data, P: Data")]
struct Hall<R, P> {
    champion: u32,
    checks: u32,
    matches: u64,
    promotions: Vec<u32>,
    last: Value,
    members: Vec<Team<R, P>>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(bound = "R: Data, P: Data")]
pub struct Run<R, P> {
    format: u32,
    pub id: String,
    version: u32,
    pub generation: u32,
    pub matches: u64,
    start: u64,
    pub stage: usize,
    entries: Vec<Entry<R>>,
    lines: Vec<Line<P>>,
    trios: Vec<[usize; 4]>,
    fit: Fit,
    standard: P,
    tried: u32,
    accepted: u32,
    switched: u32,
    progress: Value,
    last: Value,
    hall: Option<Hall<R, P>>,
    saved: u64,
}
pub type Training<G> = Run<<G as Game>::Robot, <G as Game>::Plan>;
#[derive(Clone, Copy)]
struct Trial {
    ids: [usize; 6],
    slot: usize,
    seed: u32,
}
/// One match that several plans play in turn: the same trio, opponents and seed.
struct Bout<'a, P> {
    trio: usize,
    trial: Trial,
    plans: Vec<&'a P>,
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
fn measure(gains: impl IntoIterator<Item = f64>) -> Gain {
    let mut n = 0.;
    let mut sum = 0.;
    let mut squares = 0.;
    let mut improved = 0;
    for d in gains {
        n += 1.;
        sum += d;
        squares += d * d;
        improved += usize::from(d > 0.)
    }
    let mean = sum / n;
    Gain { mean, se: ((squares / n - mean * mean).max(0.) / (n - 1.)).sqrt(), improved }
}
fn gains(rows: &[ResultRow]) -> impl Iterator<Item = f64> {
    rows.as_chunks::<2>().0.iter().map(|[a, b]| (b.margin - a.margin) as f64)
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
        if [0, 3].iter().all(|&s| G::legal(from_fn(|k| &pool[ids[s + k]]))) {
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
        actions: if collect { game.decisions(trial.slot).to_vec() } else { vec![] },
    }
}
fn write(path: &Path, v: &impl Serialize) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    let bytes = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, path)).map_err(|e| e.to_string())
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
        let mut roster = robots;
        for r in &mut roster {
            G::assign(r, &standard)
        }
        let trios = teams::trios::<G>(&roster);
        for _ in 0..20 {
            let candidate = G::mutate_plan(&plans[rng.index(plans.len())], &standard, &mut rng);
            if G::valid_plan(&candidate) && !plans.contains(&candidate) {
                plans.push(candidate);
                break;
            }
        }
        Ok(Self {
            format: FORMAT,
            id: format!("{}-{}", G::VERSION, now()),
            version: G::VERSION,
            generation: 0,
            matches: 0,
            start: 0,
            stage: 0,
            entries: roster
                .iter()
                .cloned()
                .map(|robot| Entry { robot, wins: 0, result: Value::Null })
                .collect(),
            fit: Fit::new(trios.len(), plans.len()),
            lines: plans.iter().map(|plan| Line { plan: plan.clone(), tuned: 0 }).collect(),
            standard,
            tried: 0,
            accepted: 0,
            switched: 0,
            progress: Value::Null,
            last: Value::Null,
            hall: hall.then(|| Hall {
                champion: 0,
                checks: 0,
                matches: 0,
                promotions: vec![],
                last: Value::Null,
                members: vec![Team { robots: roster, plans, trios: trios.clone() }],
            }),
            trios,
            saved: now(),
        })
    }
    pub fn roster(&self) -> Vec<R> {
        self.entries.iter().map(|e| e.robot.clone()).collect()
    }
    /// The robots as they are now, each trio with its own plan.
    pub fn team(&self) -> Team<R, P> {
        Team {
            robots: self.roster(),
            plans: self.lines.iter().map(|l| l.plan.clone()).collect(),
            trios: self.trios.clone(),
        }
    }
    pub fn total(&self) -> u64 {
        self.matches + self.hall.as_ref().map_or(0, |h| h.matches)
    }
    pub fn load<G: Game<Robot = R, Plan = P>>(root: &Path) -> Result<Self, String> {
        let value: Value =
            serde_json::from_slice(&fs::read(root.join("checkpoint.json")).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        if value["format"] != FORMAT {
            return Err("This run is from an older trainer, where all alliances played one plan. It cannot continue. \
                        Start a new run in another folder"
                .into());
        }
        let state: Self = serde_json::from_value(value).map_err(|e| e.to_string())?;
        if state.version != G::VERSION
            || !(1..=32).contains(&state.entries.len())
            || state.stage >= state.entries.len() + TESTS + FITS
            || !state.id.chars().all(|c| c == '-' || c.is_ascii_digit())
        {
            return Err("Invalid training checkpoint".into());
        }
        for e in &state.entries {
            G::validate(&e.robot)?
        }
        let team = state.team();
        let (own, all) = (&team.trios, teams::trios::<G>(&team.robots));
        if !team.valid::<G>()
            || own.len() != all.len()
            || own.iter().zip(&all).any(|(a, b)| a[..3] != b[..3])
            || !state.fit.valid(own.len(), team.plans.len())
        {
            return Err("Invalid plans in the training checkpoint".into());
        }
        if let Some(h) = &state.hall
            && (h.members.is_empty()
                || h.members.iter().any(|m| m.robots.len() != state.entries.len() || !m.valid::<G>()))
        {
            return Err("Invalid Hall checkpoint".into());
        }
        Ok(state)
    }
    pub fn save(&mut self, root: &Path) -> Result<(), String> {
        let folder = root.join(&self.id);
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        self.saved = now();
        if self.stage == 0 {
            write(&folder.join(format!("{}.json", self.generation)), &{
                let team = self.team();
                json!({"id":self.id,"generation":self.generation,"robots":team.robots,"plans":team.plans,"trios":team.trios})
            })?
        }
        write(&root.join("checkpoint.json"), self)
    }
    pub fn status<G: Game<Robot = R, Plan = P>>(&self, running: bool) -> Value {
        let hall=self.hall.as_ref().map(|h|json!({"checks":h.checks,"matches":h.matches,"champion":h.champion,"last":h.last,"promotions":h.promotions}));
        let progress = self.matches - self.start;
        json!({"id":self.id,"running":running,"matches":self.matches,"savedAt":self.saved,"generation":self.generation,
 "generations":(0..=self.generation).collect::<Vec<_>>(),"entries":self.entries,"last":self.last,"trials":PAIRS,"progress":progress,
 "perGeneration":progress+((self.entries.len()+TESTS+FITS-self.stage)*2*PAIRS)as u64,"perGenerationIsMinimum":true,
 "plans":{"groups":self.groups::<G>(),"alliances":self.trios.len(),"stats":{"tried":self.tried,"accepted":self.accepted,"switched":self.switched},"progress":self.progress},"hall":hall})
    }
    /// The plans in use, the most common first, with the alliances that play them.
    fn groups<G: Game<Robot = R, Plan = P>>(&self) -> Vec<Value> {
        let mut groups: Vec<_> = (0..self.lines.len())
            .map(|p| (p, self.trios.iter().filter(|t| t[3] == p).collect::<Vec<_>>()))
            .filter(|g| !g.1.is_empty())
            .collect();
        groups.sort_by_key(|g| std::cmp::Reverse(g.1.len()));
        let name = |i: usize| G::name(&self.entries[i].robot);
        groups
            .iter()
            .map(|(p, trios)| {
                let names: Vec<_> =
                    trios.iter().take(60).map(|t| [name(t[0]), name(t[1]), name(t[2])].join(", ")).collect();
                json!({"description":G::describe_plan(&self.lines[*p].plan),"count":trios.len(),"alliances":names})
            })
            .collect()
    }
    fn rivals<'a>(
        &'a self,
        trial: usize,
        seed: u32,
        pool: &'a Team<R, P>,
        default: &'a Team<R, P>,
    ) -> &'a Team<R, P> {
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
        pool: &Team<R, P>,
        default: &Team<R, P>,
        rng: &mut Random,
    ) -> Result<(), String> {
        let index = self.stage;
        let revive = self.hall.is_some() && (self.generation as usize + index) % 7 == 0;
        // One of the alliances of this robot. The change must matter under the plan they play.
        let own: Vec<_> = (0..self.trios.len()).filter(|&t| self.trios[t][..3].contains(&index)).collect();
        let home = own[rng.index(own.len())];
        let plan = &pool.plans[self.trios[home][3]];
        let count = pool.robots.len();
        let mut candidate;
        let mut rows;
        let mut draws = 0;
        loop {
            candidate = pool.robots[index].clone();
            G::assign(&mut candidate, plan);
            if let Some(h) = &self.hall
                && revive
            {
                candidate = h.members.last().unwrap().robots[index].clone()
            } else {
                let donor = (index + 1 + rng.index((count - 1).max(1))) % count;
                G::mutate(&mut candidate, &pool.robots[donor], self.generation, rng)
            }
            G::assign(&mut candidate, plan);
            draws += 1;
            rows = self.compare::<G>(pool, default, rng, &candidate, PROBE, Some(home))?;
            let idle =
                rows.as_chunks::<2>().0.iter().all(|[a, b]| a.score == b.score && a.actions == b.actions);
            if !idle || revive || draws > REDRAWS {
                break;
            }
        }
        rows.extend(self.compare::<G>(pool, default, rng, &candidate, PAIRS - PROBE, None)?);
        let mut gain = measure(gains(&rows));
        let mut promoted = gain.passes(1.);
        if promoted {
            rows = self.compare::<G>(pool, default, rng, &candidate, CONFIRM, None)?;
            gain = measure(gains(&rows));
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
    /// The first two are in the trio `home`, where the change matters if it matters at all.
    fn compare<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &Team<R, P>,
        default: &Team<R, P>,
        rng: &mut Random,
        candidate: &R,
        count: usize,
        home: Option<usize>,
    ) -> Result<Vec<ResultRow>, String> {
        let index = self.stage;
        let mut trials = Vec::with_capacity(count);
        for k in 0..count {
            if let Some(home) = home
                && k < 2
            {
                let mut trial = self.bout(home, k, vec![], rng).trial;
                trial.slot = (trial.slot..trial.slot + 3).find(|&i| trial.ids[i] == index).unwrap();
                trials.push(trial);
                continue;
            }
            let slot = 3 * ((self.generation as usize + index + k) % 2) + (index + k) % 3;
            trials.push(Trial {
                slot,
                ids: draft::<G>(&pool.robots, Some((slot, index)), rng)?,
                seed: rng.0 >> 1,
            })
        }
        // Indexed parallel iteration preserves the baseline/challenger order.
        let rows: Vec<_> = (0..2 * count)
            .into_par_iter()
            .map(|n| {
                let t = trials[n / 2];
                let rival = self.rivals(n / 2, t.seed, pool, default);
                let sides: [_; 2] = from_fn(|side| {
                    let ids = from_fn(|k| t.ids[3 * side + k]);
                    if side != t.slot / 3 {
                        return rival.alliance::<G>(ids);
                    }
                    let mut own = pool.alliance::<G>(ids);
                    if n % 2 == 1 {
                        let robot = &mut own[t.slot % 3];
                        *robot = candidate.clone();
                        G::assign(robot, pool.plan(ids).unwrap())
                    }
                    own
                });
                evaluate::<G>(from_fn(|k| &sides[k / 3][k % 3]), t, true)
            })
            .collect();
        self.matches += rows.len() as u64;
        Ok(rows)
    }
    /// The robots of a trio at random stations.
    fn mix(&self, trio: usize, rng: &mut Random) -> [usize; 3] {
        let mut ids = from_fn(|i| self.trios[trio][i]);
        for i in [2, 1] {
            ids.swap(i, rng.index(i + 1))
        }
        ids
    }
    /// A match for one trio against a random other one, if possible of other robots.
    fn bout<'a>(&self, trio: usize, k: usize, plans: Vec<&'a P>, rng: &mut Random) -> Bout<'a, P> {
        let own = self.mix(trio, rng);
        let mut other = own;
        for _ in 0..50 {
            let t = rng.index(self.trios.len());
            other = self.mix(t, rng);
            if !other.iter().any(|i| own.contains(i)) {
                break;
            }
        }
        let slot = 3 * (k % 2);
        let ids = from_fn(|i| if i / 3 == slot / 3 { own[i % 3] } else { other[i % 3] });
        Bout { trio, trial: Trial { ids, slot, seed: rng.0 >> 1 }, plans }
    }
    /// Play every bout once with each of its plans. Gives the margins of that alliance.
    fn play_plans<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &Team<R, P>,
        default: &Team<R, P>,
        bouts: &[Bout<P>],
    ) -> Vec<Vec<f64>> {
        let jobs: Vec<_> =
            bouts.iter().enumerate().flat_map(|(k, b)| (0..b.plans.len()).map(move |p| (k, p))).collect();
        let rows: Vec<_> = jobs
            .par_iter()
            .map(|&(k, p)| {
                let t = bouts[k].trial;
                let rival = self.rivals(k / 2, t.seed, pool, default);
                let sides: [_; 2] = from_fn(|side| {
                    let ids: [usize; 3] = from_fn(|i| t.ids[3 * side + i]);
                    if side != t.slot / 3 {
                        return rival.alliance::<G>(ids);
                    }
                    ids.map(|i| {
                        let mut robot = pool.robots[i].clone();
                        G::assign(&mut robot, bouts[k].plans[p]);
                        robot
                    })
                });
                evaluate::<G>(from_fn(|i| &sides[i / 3][i % 3]), t, false)
            })
            .collect();
        self.matches += rows.len() as u64;
        if let Some(row) = rows.last() {
            let [red, blue] = row.score;
            self.last = json!({"name":"Alliance plan","red":red,"blue":blue})
        }
        let mut rows = rows.iter().map(|r| r.margin as f64);
        bouts.iter().map(|b| rows.by_ref().take(b.plans.len()).collect()).collect()
    }
    /// Which plan suits which alliance? Every trio plays its present plan and some others in the same matches.
    fn suit<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &Team<R, P>,
        default: &Team<R, P>,
        rng: &mut Random,
    ) {
        let tests = self.fit.next(&self.trios, rng);
        let mut bouts = vec![];
        for (trio, rivals) in &tests {
            let present = self.trios[*trio][3];
            for _ in 0..BLOCK {
                let plans = [present].iter().chain(rivals).map(|&p| &pool.plans[p]).collect();
                bouts.push(self.bout(*trio, bouts.len(), plans, rng))
            }
        }
        let rows = self.play_plans::<G>(pool, default, &bouts);
        for (row, (trio, rivals)) in rows.iter().zip(tests.iter().flat_map(|t| [t; BLOCK])) {
            for (&plan, margin) in rivals.iter().zip(&row[1..]) {
                self.fit.add(*trio, plan, margin - row[0])
            }
        }
        self.switched += self.fit.settle(&mut self.trios)
    }
    /// Change one plan and test it in alliances that the plan suits, against the best plan each of them has now.
    fn plan<G: Game<Robot = R, Plan = P>>(
        &mut self,
        pool: &Team<R, P>,
        default: &Team<R, P>,
        rng: &mut Random,
    ) {
        self.tried += 1;
        // Three of four times a plan that is in use.
        let used = |p: usize| self.trios.iter().any(|t| t[3] == p);
        let parent = (0..self.lines.len())
            .filter(|&p| self.tried % 4 == 0 || used(p))
            .min_by_key(|&p| self.lines[p].tuned)
            .unwrap();
        self.lines[parent].tuned = self.tried;
        let Some(next) = (0..20).find_map(|_| {
            let donor = &pool.plans[rng.index(pool.plans.len())];
            let p = G::mutate_plan(&pool.plans[parent], donor, rng);
            (G::valid_plan(&p) && !pool.plans.contains(&p)).then_some(p)
        }) else {
            return;
        };
        // The trios that play the parent in random order, then those that might.
        let belief = self.fit.belief(&self.trios);
        let mut order: Vec<_> = (0..self.trios.len())
            .map(|t| {
                let present = self.trios[t][3];
                let (gain, se) = belief.gain(&self.fit, t, present, parent);
                let rank = if present == parent { 1e9 + rng.draw() } else { gain + se };
                (t, rank)
            })
            .collect();
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        let close = order.iter().filter(|o| o.1 > 0.).count();
        order.truncate(close.clamp(1, 6));
        let trios: Vec<_> = order.iter().map(|o| o.0).collect();
        let mut test = |run: &mut Self, trios: &[usize], count: usize| {
            let bouts: Vec<_> = (0..count)
                .map(|k| {
                    let t = trios[k / 2 % trios.len()];
                    run.bout(t, k, vec![&pool.plans[run.trios[t][3]], &next], rng)
                })
                .collect();
            let rows = run.play_plans::<G>(pool, default, &bouts);
            let list: Vec<_> = bouts.iter().zip(&rows).map(|(b, r)| (b.trio, r[1] - r[0])).collect();
            list
        };
        let of =
            |list: &[(usize, f64)], t: usize| measure(list.iter().filter(|x| x.0 == t).map(|x| x.1)).mean;
        let screen = test(self, &trios, PAIRS);
        if !measure(screen.iter().map(|x| x.1)).passes(1.) {
            return;
        }
        // Only new matches decide, because the best of many tries is partly luck.
        let good: Vec<_> = trios.into_iter().filter(|&t| of(&screen, t) > 0.).collect();
        let list = test(self, &good, 2 * PAIRS);
        let gain = measure(list.iter().map(|x| x.1));
        if !gain.passes(1.64) {
            return;
        }
        self.accepted += 1;
        let line = self.lines.len();
        self.lines.push(Line { plan: next, tuned: self.tried });
        for t in 0..self.trios.len() {
            // Until it is tested there, the change does nothing for the other alliances.
            let (n, mean) = self.fit.cells[t][parent];
            let known = if self.trios[t][3] == parent { (2., 0.) } else { (n.min(2.), mean) };
            self.fit.cells[t].push(known);
            if good.contains(&t) {
                let own = (gain.mean + of(&list, t)) / 2.;
                let tests = list.iter().filter(|x| x.0 == t).count() as f64;
                self.fit.cells[t][line] = (tests, own);
                if own > 0. {
                    self.fit.switch(t, &mut self.trios[t], line)
                }
            }
        }
        if self.lines.len() > PLANS {
            self.forget()
        }
    }
    /// Drop the plan that is furthest from being played.
    fn forget(&mut self) {
        let belief = self.fit.belief(&self.trios);
        let hope = |p: usize| {
            let gains = self.trios.iter().enumerate().map(|(t, trio)| {
                let (gain, se) = belief.gain(&self.fit, t, trio[3], p);
                gain + se
            });
            gains.fold(f64::MIN, f64::max)
        };
        let idle = (0..self.lines.len()).filter(|&p| self.trios.iter().all(|t| t[3] != p));
        if let Some((p, _)) = idle.map(|p| (p, hope(p))).min_by(|a, b| a.1.total_cmp(&b.1)) {
            self.lines.remove(p);
            for (row, trio) in self.fit.cells.iter_mut().zip(&mut self.trios) {
                row.remove(p);
                trio[3] -= usize::from(trio[3] > p)
            }
        }
    }
    /// How much better all alliances are with their own plans than with the standard plan.
    fn check_plans<G: Game<Robot = R, Plan = P>>(&mut self, default: &Team<R, P>, rng: &mut Random) {
        let pool = self.team();
        let standard = self.standard.clone();
        let bouts: Vec<_> = (0..2 * PAIRS)
            .map(|k| {
                let t = rng.index(self.trios.len());
                self.bout(t, k, vec![&standard, &pool.plans[self.trios[t][3]]], rng)
            })
            .collect();
        let rows = self.play_plans::<G>(&pool, default, &bouts);
        let gain = measure(rows.iter().map(|r| r[1] - r[0]));
        self.progress = json!({"mean":gain.mean,"se":gain.se})
    }
    fn hall<G: Game<Robot = R, Plan = P>>(&mut self, rng: &mut Random) -> Result<(), String> {
        let pool = self.team();
        let Some(h) = &mut self.hall else {
            return Ok(());
        };
        let champ = h.members.last().unwrap();
        let mut rounds = vec![];
        for round in 0..60 {
            let ids = draft::<G>(&pool.robots, Some((0, round % pool.robots.len())), rng)?;
            rounds.push((ids, rng.0 >> 1))
        }
        let margins: Vec<_> = (0..120)
            .into_par_iter()
            .map(|n| {
                let (ids, seed) = rounds[n / 2];
                let side = n % 2;
                let sides: [_; 2] = from_fn(|s| {
                    let team = if s == side { &pool } else { champ };
                    team.alliance::<G>(from_fn(|i| ids[i]))
                });
                let score = play::<G>(from_fn(|i| &sides[i / 3][i % 3]), seed, Mode::Train).score;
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
    /// Shown and saved alone, a robot carries the plan that most of its alliances play.
    fn label<G: Game<Robot = R, Plan = P>>(&mut self) {
        for (i, e) in self.entries.iter_mut().enumerate() {
            let mut count = vec![0; self.lines.len()];
            for t in &self.trios {
                count[t[3]] += usize::from(t[..3].contains(&i))
            }
            let plan = (0..count.len()).rev().max_by_key(|&p| count[p]).unwrap();
            G::assign(&mut e.robot, &self.lines[plan].plan)
        }
    }
    /// Finish one challenger, including any fresh-seed confirmation and audit.
    /// Every boundary can be checkpointed without serializing worker state.
    pub fn advance<G: Game<Robot = R, Plan = P>>(&mut self) -> Result<(), String> {
        let mut rng =
            Random((self.generation.wrapping_mul(64) + self.stage as u32 + 1).wrapping_mul(0x9e3779b9));
        let pool = self.team();
        let count = pool.robots.len();
        let mut default = Team {
            robots: pool.robots.clone(),
            plans: vec![self.standard.clone()],
            trios: pool.trios.iter().map(|t| [t[0], t[1], t[2], 0]).collect(),
        };
        for r in &mut default.robots {
            G::baseline(r)
        }
        if self.stage < count {
            self.solo::<G>(&pool, &default, &mut rng)?
        } else if self.stage < count + TESTS {
            self.plan::<G>(&pool, &default, &mut rng)
        } else {
            self.suit::<G>(&pool, &default, &mut rng)
        }
        self.stage += 1;
        if self.stage == count + TESTS + FITS {
            self.stage = 0;
            self.generation += 1;
            self.start = self.matches;
            self.fit.fade();
            if self.generation % 10 == 0 {
                self.check_plans::<G>(&default, &mut rng);
                self.start = self.matches;
                self.hall::<G>(&mut rng)?
            }
        }
        self.label::<G>();
        Ok(())
    }
}
