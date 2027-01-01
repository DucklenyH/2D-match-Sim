//! Which plan suits which alliance. Everything here is learned from results of matches.
use super::*;

/// Tests in a row for one trio and one plan, always against the same opponents as the plan it has now.
pub(crate) const BLOCK: usize = 4;
/// Plans tried in one block, next to the present one.
pub(crate) const RIVALS: usize = 3;
/// A test counts this much less after every generation, because the robots change.
const FADE: f64 = 0.98;

/// A roster with its plans. `trios` holds three robot numbers in rising order and the number of the plan they play.
/// Generation files have this form. Files without plans are from the older trainer: there each robot carries its plan.
#[derive(Clone, Serialize, Deserialize)]
pub struct Team<R, P> {
    pub robots: Vec<R>,
    #[serde(default = "Vec::new")]
    pub plans: Vec<P>,
    #[serde(default)]
    pub trios: Vec<[usize; 4]>,
}
impl<R: Data, P: Data + PartialEq> Team<R, P> {
    pub fn plan(&self, ids: [usize; 3]) -> Option<&P> {
        let mut key = ids;
        key.sort_unstable();
        let place = self.trios.binary_search_by(|t| t[..3].cmp(&key)).ok()?;
        self.plans.get(self.trios[place][3])
    }
    /// Three robots, each with the plan that this trio plays.
    pub fn alliance<G: Game<Robot = R, Plan = P>>(&self, ids: [usize; 3]) -> [R; 3] {
        let plan = self.plan(ids);
        ids.map(|i| {
            let mut robot = self.robots[i].clone();
            if let Some(plan) = plan {
                G::assign(&mut robot, plan)
            }
            robot
        })
    }
    pub(crate) fn valid<G: Game<Robot = R, Plan = P>>(&self) -> bool {
        let n = self.robots.len();
        self.robots.iter().all(|r| G::validate(r).is_ok())
            && self.plans.iter().all(G::valid_plan)
            && !self.trios.is_empty()
            && self.trios.iter().all(|t| t[..3].iter().all(|&i| i < n) && t[3] < self.plans.len())
            && self.trios.is_sorted()
    }
}
/// Every trio that may play. Rosters below six robots use robots more than once.
pub(crate) fn trios<G: Game>(pool: &[G::Robot]) -> Vec<[usize; 4]> {
    let n = pool.len();
    let gap = usize::from(n >= 6);
    let mut list = vec![];
    for a in 0..n {
        for b in a + gap..n {
            for c in b + gap..n {
                if G::legal([&pool[a], &pool[b], &pool[c]]) {
                    list.push([a, b, c, 0])
                }
            }
        }
    }
    list
}

/// Results of one plan in one trio: number of tests, and how much better it was than the present plan of that trio.
pub(crate) type Cell = (f64, f64);
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Fit {
    pub cells: Vec<Vec<Cell>>,
    /// Number of repeated tests and the sum of their squared differences.
    noise: (f64, f64),
}
/// What the results say. A plan with few tests in a trio counts for what it does in other trios, and the more so the less
/// that plan differs from trio to trio.
pub(crate) struct Belief {
    value: Vec<f64>,
    pull: Vec<f64>,
    noise: f64,
}
impl Belief {
    /// Expected gain over the present plan and its standard error.
    pub fn gain(&self, fit: &Fit, trio: usize, present: usize, plan: usize) -> (f64, f64) {
        if plan == present {
            return (0., 0.);
        }
        let (n, mean) = fit.cells[trio][plan];
        let pull = self.pull[plan];
        let prior = self.value[plan] - self.value[present];
        ((n * mean + pull * prior) / (n + pull), (self.noise / (n + pull)).sqrt())
    }
}
impl Fit {
    pub fn new(trios: usize, plans: usize) -> Self {
        Self { cells: vec![vec![(0., 0.); plans]; trios], noise: (0., 0.) }
    }
    pub fn valid(&self, trios: usize, plans: usize) -> bool {
        self.cells.len() == trios && self.cells.iter().all(|row| row.len() == plans)
    }
    pub fn fade(&mut self) {
        for cell in self.cells.iter_mut().flatten() {
            cell.0 *= FADE
        }
    }
    pub fn add(&mut self, trio: usize, plan: usize, gain: f64) {
        let (n, mean) = &mut self.cells[trio][plan];
        let before = gain - *mean;
        *n += 1.;
        *mean += before / *n;
        if *n > 1.5 {
            self.noise.0 += 1.;
            self.noise.1 += before * (gain - *mean)
        }
    }
    pub fn belief(&self, trios: &[[usize; 4]]) -> Belief {
        let plans = self.cells[0].len();
        let noise = if self.noise.0 > 0. { (self.noise.1 / self.noise.0).max(1e-6) } else { 1. };
        // Results compare two plans at a time. This finds one value per plan that explains them best.
        let mut value = vec![0.; plans];
        for _ in 0..40 {
            let mut sums = vec![(1., 0.); plans];
            for (row, trio) in self.cells.iter().zip(trios) {
                let present = trio[3];
                for (plan, &(n, mean)) in row.iter().enumerate() {
                    if plan != present && n > 0. {
                        sums[plan].0 += n;
                        sums[plan].1 += n * (value[present] + mean);
                        sums[present].0 += n;
                        sums[present].1 += n * (value[plan] - mean)
                    }
                }
            }
            for (v, (n, sum)) in value.iter_mut().zip(sums) {
                *v = (*v + sum / n) / 2.
            }
        }
        let pull = (0..plans)
            .map(|plan| {
                let (mut tests, mut squares, mut cells) = (0., 0., 0.);
                for (row, trio) in self.cells.iter().zip(trios) {
                    let (n, mean) = row[plan];
                    if plan != trio[3] && n > 0. {
                        tests += n;
                        squares += n * (mean - value[plan] + value[trio[3]]).powi(2);
                        cells += 1.
                    }
                }
                if tests == 0. {
                    return 4.;
                }
                let spread = (squares - cells * noise) / tests;
                if spread > 0. { (noise / spread).clamp(1., 16.) } else { 16. }
            })
            .collect();
        Belief { value, pull, noise }
    }
    /// The next tests: plans with hardly any results, and those that may well be better than the present one.
    pub fn next(&self, trios: &[[usize; 4]], rng: &mut Random) -> Vec<(usize, Vec<usize>)> {
        let plans = self.cells[0].len();
        if plans < 2 {
            return vec![];
        }
        let belief = self.belief(trios);
        let mut seen = self.clone();
        let unknown = |seen: &Self, t: usize| {
            (0..plans).filter(|&p| p != trios[t][3] && seen.cells[t][p].0 < 1.).count().min(RIVALS)
        };
        let new = |seen: &Self| {
            seen.cells.iter().zip(trios).any(|(row, t)| (0..plans).any(|p| p != t[3] && row[p].0 == 0.))
        };
        let count = if new(&seen) { 20 } else { 5 };
        let mut list = vec![];
        for k in 0..count {
            let first = rng.index(trios.len());
            let order = (0..trios.len()).map(|i| (first + i) % trios.len());
            let hopeful = |t: usize, p: usize| {
                let (mean, se) = belief.gain(&seen, t, trios[t][3], p);
                mean + se
            };
            let search = if count == 20 { k % 4 != 3 } else { k == 0 };
            let trio = if search && (0..trios.len()).any(|t| unknown(&seen, t) > 0) {
                order.max_by_key(|&t| unknown(&seen, t)).unwrap()
            } else {
                let best = |t: usize| {
                    (0..plans).filter(|&p| p != trios[t][3]).map(|p| hopeful(t, p)).fold(f64::MIN, f64::max)
                };
                order.map(|t| (t, best(t))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
            };
            let mut choice: Vec<_> = (0..plans).filter(|&p| p != trios[trio][3]).collect();
            choice.sort_by(|&a, &b| {
                let blank = |p: usize| search && seen.cells[trio][p].0 < 1.;
                blank(b).cmp(&blank(a)).then(hopeful(trio, b).total_cmp(&hopeful(trio, a)))
            });
            choice.truncate(RIVALS);
            for &p in &choice {
                let cell = &mut seen.cells[trio][p];
                if cell.0 == 0. {
                    cell.1 = belief.value[p] - belief.value[trios[trio][3]]
                }
                cell.0 += BLOCK as f64
            }
            list.push((trio, choice))
        }
        list
    }
    /// Give each trio the plan that its results favour. Returns how many changed.
    pub fn settle(&mut self, trios: &mut [[usize; 4]]) -> u32 {
        let belief = self.belief(trios);
        let mut changed = 0;
        for (t, trio) in trios.iter_mut().enumerate() {
            let best = (0..self.cells[t].len())
                .filter(|&p| p != trio[3] && self.cells[t][p].0 >= BLOCK as f64 * 0.9)
                .map(|p| {
                    let (mean, se) = belief.gain(self, t, trio[3], p);
                    (p, mean - 0.5 * se)
                })
                .max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((plan, sure)) = best
                && sure > 0.
            {
                self.switch(t, trio, plan);
                changed += 1
            }
        }
        changed
    }
    /// Make `plan` the present one. All gains are measured against the present plan, so they shift.
    pub fn switch(&mut self, t: usize, trio: &mut [usize; 4], plan: usize) {
        let row = &mut self.cells[t];
        let (tests, gain) = row[plan];
        for (n, mean) in row.iter_mut() {
            if *n > 0. {
                *n = *n * tests / (*n + tests);
                *mean -= gain
            }
        }
        row[trio[3]] = (tests, -gain);
        row[plan] = (0., 0.);
        trio[3] = plan
    }
}
