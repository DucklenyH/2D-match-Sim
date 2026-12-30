use super::*;
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Job {
    Flex,
    Cave,
    Race,
    Feed,
    Defend,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Race {
    lead: i32,
    give_up: i32,
    helpers: usize,
    from: i32,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lost {
    Own,
    Climb,
    Guard,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Plan {
    version: u8,
    jobs: [Job; 3],
    after: Job,
    race: Race,
    pub lost: Lost,
}
pub struct Team {
    pub plan: Plan,
    base: [Job; 3],
    pub jobs: [Job; 3],
    since: [f64; 3],
    pub racing: bool,
    pub runner: Option<usize>,
    pub guard: usize,
    pub skill: f64,
    priority: [usize; 3],
}
fn value(r: &Robot, j: Job) -> f64 {
    let speed = r.cruise();
    let trip = 22. / speed + r.mine_time + r.alignment;
    let place =
        if r.max_cave_level == 2 { 3.6 } else { 2.7 } * r.place_accuracy / (trip + r.place_time);
    match j {
        Job::Cave => place,
        Job::Race => {
            if r.shot_range >= 2.2 {
                2.6 * r.accuracy / (trip + 1. / r.throughput - 3. / speed)
            } else {
                2.6 * r.place_accuracy / (trip + r.place_time * 0.7)
            }
        }
        Job::Feed => 1.6 * r.pass_accuracy / (12. / speed + r.intake + r.alignment),
        Job::Defend => 0.45 - place * 0.5 + 0.02 * speed,
        Job::Flex => 0.3,
    }
}
impl Team {
    pub fn new(rs: [&Robot; 3]) -> Self {
        static DEFAULT: OnceLock<Plan> = OnceLock::new();
        let plan = rs[0]
            .alliance_plan
            .filter(|p| rs.iter().all(|r| r.alliance_plan == Some(*p)))
            .unwrap_or_else(|| *DEFAULT.get_or_init(|| Crystal::plans()[0]));
        let mut base = plan.jobs;
        let mut best = f64::NEG_INFINITY;
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let jobs = order.map(|k| plan.jobs[k]);
            let score = (0..3).map(|k| value(rs[k], jobs[k])).sum::<f64>();
            if score > best + 1e-9 {
                best = score;
                base = jobs
            }
        }
        let mut priority = [0, 1, 2];
        priority.sort_by(|&i, &j| value(rs[j], Job::Race).total_cmp(&value(rs[i], Job::Race)));
        let runner = (0..3).rev().filter(|&k| rs[k].gem()).max_by(|&i, &j| {
            let val = |r: &Robot| r.gemstone_chance - 0.03 * r.gemstone_time;
            val(rs[i]).total_cmp(&val(rs[j]))
        });
        let guard = (0..3)
            .min_by(|&i, &j| rs[i].dock_chance.total_cmp(&rs[j].dock_chance))
            .unwrap();
        Self {
            plan,
            base,
            jobs: base,
            since: [-99.; 3],
            racing: true,
            runner,
            guard,
            priority,
            skill: rs
                .iter()
                .filter(|r| r.gem())
                .map(|r| r.gemstone_chance)
                .fold(0., f64::max),
        }
    }
    pub fn update(&mut self, t: f64, ahead: i32, mid: bool, bots: &[Bot]) {
        let race = self.plan.race;
        self.racing = ahead < race.lead - if self.racing { 0 } else { 2 } && ahead > -race.give_up;
        let mut want = self.base.map(|j| {
            if j == Job::Feed && !mid {
                self.plan.after
            } else {
                j
            }
        });
        if self.racing && t >= race.from as f64 {
            let mut left = race.helpers;
            for k in self.priority {
                if left > 0 && want[k] != Job::Race {
                    want[k] = Job::Race;
                    left -= 1
                }
            }
        }
        for k in 0..3 {
            if self.jobs[k] != want[k]
                && t - self.since[k] >= 6.
                && (bots[k].load.is_none() || want[k] == Job::Race || self.jobs[k] == Job::Race)
            {
                self.jobs[k] = want[k];
                self.since[k] = t
            }
        }
    }
}
pub fn schedule(rs: [&Robot; 6]) -> [Vec<Command>; 6] {
    let mut taken = [[false; 16]; 2];
    for (i, r) in rs.iter().enumerate() {
        for c in r.auto_path.iter().flatten() {
            match c {
                Command::Wing { slot } => taken[i / 3][*slot] = true,
                Command::Midline { slot } => taken[i / 3][8 + slot] = true,
                _ => {}
            }
        }
    }
    from_fn(|i| {
        let r = rs[i];
        let k = i % 3;
        let s = i / 3;
        if let Some(p) = &r.auto_path {
            return p.clone();
        }
        let first = if r.role == "Classifier" {
            Command::Classifier
        } else {
            Command::Cave
        };
        let mut path = vec![first];
        let plan = match r.auto_plan.as_str() {
            "Adaptive" if r.tier == "Third" => "Preload only",
            "Adaptive" if k == 0 && !team(s).any(|j| rs[j].auto_plan == "Midline rush") => {
                "Midline rush"
            }
            "Adaptive" => "Wing clear",
            p => p,
        };
        if plan == "Preload only" {
            path.push(Command::Move {
                x: 3.2,
                y: [2.1, 5.9, 7.1][k],
            })
        } else if plan == "Midline rush" || plan == "Wing clear" {
            let mid = plan == "Midline rush";
            let order = if mid {
                [[1, 2, 0, 3], [5, 4, 6, 7], [3, 4, 2, 5]]
            } else {
                [[0, 1, 2, 3], [1, 2, 0, 3], [3, 2, 1, 0]]
            };
            for slot in order[k] {
                let used = &mut taken[s][slot + if mid { 8 } else { 0 }];
                if !*used && path.len() < 5 {
                    if mid {
                        path.extend([Command::Midline { slot }, Command::Cave])
                    } else {
                        path.extend([Command::Wing { slot }, first])
                    }
                }
                *used = true
            }
        }
        path
    })
}
impl Game for Crystal {
    fn baseline(r: &mut Robot) {
        r.crystal_tuning = None;
        r.learned_crystal_policy = None;
    }
    fn name(r: &Robot) -> &str {
        &r.name
    }
    fn action_count() -> usize {
        ACTIONS.len()
    }
    type State<'a> = State<'a>;
    type Robot = Robot;
    type Plan = Plan;
    const VERSION: u32 = 2027;
    const STEPS: usize = 3120;
    const AUTO_STEPS: usize = 360;
    fn start(rs: [&Robot; 6], seed: u32, record: bool) -> State<'_> {
        State::new(rs, seed, record)
    }
    fn presets() -> Vec<Robot> {
        serde_json::from_str(include_str!("../presets.json")).unwrap()
    }
    fn plans() -> Vec<Plan> {
        serde_json::from_str(include_str!("../plans.json")).unwrap()
    }
    fn project() -> Value {
        json!({"game":{"version":2027,"name":"CRYSTAL CAVERNS","width":W,"height":H,"auto":15,"teleop":135,"endgame":15},"seed":42,"robots":&Self::presets()[..6]})
    }
    fn legal(rs: [&Robot; 3]) -> bool {
        rs.iter().filter(|r| r.tier == "Third").count() == 1
    }
    fn assign(r: &mut Robot, p: &Plan) {
        r.alliance_plan = Some(*p)
    }
    fn valid_plan(p: &Plan) -> bool {
        p.version == 1
            && p.after != Job::Feed
            && (1..=12).contains(&p.race.lead)
            && (2..=20).contains(&p.race.give_up)
            && p.race.helpers <= 2
            && (30..=130).contains(&p.race.from)
    }
    fn describe_plan(p: &Plan) -> String {
        format!(
            "{:?} + {:?} + {:?} · race to +{}, give up at -{} · {:?} if lost",
            p.jobs[0], p.jobs[1], p.jobs[2], p.race.lead, p.race.give_up, p.lost
        )
    }
    fn mutate_plan(old: &Plan, d: &Plan, rng: &mut Random) -> Plan {
        let mut p = *old;
        let x = rng.draw();
        let jobs = [Job::Flex, Job::Cave, Job::Race, Job::Defend, Job::Feed];
        if rng.draw() < 0.25 {
            match rng.index(3) {
                0 => p.jobs = d.jobs,
                1 => p.race = d.race,
                _ => p.lost = d.lost,
            }
            if p != *old {
                return p;
            }
        }
        if x < 0.45 {
            p.jobs[rng.index(3)] = jobs[rng.index(5)]
        } else if x < 0.9 {
            let step = [-3, -2, -1, 1, 2, 3][rng.index(6)];
            let r = &mut p.race;
            match rng.index(4) {
                0 => r.lead = (r.lead + step).clamp(1, 12),
                1 => r.give_up = (r.give_up + step).clamp(2, 20),
                2 => r.helpers = (r.helpers as i32 + step.signum()).clamp(0, 2) as usize,
                _ => r.from = (r.from + rng.index(51) as i32 - 25).clamp(30, 130),
            }
        } else if rng.draw() < 0.6 {
            p.lost = [Lost::Own, Lost::Climb, Lost::Guard][rng.index(3)]
        } else {
            p.after = jobs[rng.index(4)]
        }
        p
    }
    fn describe(r: &Robot) -> String {
        format!(
            "{} · {} · {:0.1} ft/s · L{} CAVE · {:0.0}% climb",
            r.tier,
            r.role,
            r.speed / 0.3048,
            r.max_cave_level,
            r.dock_chance * 100.
        )
    }
    fn validate(r: &Robot) -> Result<(), String> {
        if r.name.trim().is_empty()
            || r.name.chars().count() > 36
            || r.capacity != 1
            || r.preload > 1
            || !(1..=2).contains(&r.max_cave_level)
        {
            return Err("Invalid name, capacity or load".into());
        }
        if !["Elite", "Strong", "Third"].contains(&r.tier.as_str())
            || ![
                "Balanced",
                "Cave cycler",
                "Classifier",
                "Feeder",
                "Defense",
                "Gemstone",
            ]
            .contains(&r.role.as_str())
            || !["Adaptive", "Wing clear", "Midline rush", "Preload only"]
                .contains(&r.auto_plan.as_str())
            || !["None", "Climb", "Gemstone", "Defend jewelry"].contains(&r.endgame.as_str())
            || r.preload_color != "auto" && !COLORS.contains(&r.preload_color.as_str())
        {
            return Err("Invalid robot setting".into());
        }
        for (x, l, h) in [
            (r.size, 0.6, 1.),
            (r.height, 0.4, 1.372),
            (r.speed, 0.5, 6.),
            (r.acceleration, 0.5, 10.),
            (r.skill, 0.1, 1.),
            (r.intake, 0.05, 3.),
            (r.mine_time, 0.2, 5.),
            (r.place_time, 0.2, 5.),
            (r.throughput, 0.2, 10.),
            (r.alignment, 0.05, 4.),
            (r.shot_range, 0., 8.),
            (r.gemstone_time, 0., 10.),
            (r.dock_time, 1., 30.),
            (r.return_at, 3., 20.),
            (r.failure, 0., 1.),
            (r.recovery, 1., 30.),
        ] {
            if !(l..=h).contains(&x) {
                return Err(format!("Setting outside {l}–{h}"));
            }
        }
        if [
            r.accuracy,
            r.place_accuracy,
            r.pass_accuracy,
            r.dock_chance,
            r.gemstone_chance,
        ]
        .into_iter()
        .chain(r.crystal_tuning.into_iter().flatten())
        .any(|x| !(0.0..=1.).contains(&x))
        {
            return Err("Expected probability in 0–1".into());
        }
        if r.alliance_plan
            .as_ref()
            .is_some_and(|p| !Self::valid_plan(p))
        {
            return Err("Invalid alliance plan".into());
        }
        if let Some(p) = &r.learned_crystal_policy {
            if p.version != 1
                || p.weights.len() != 520
                || p.weights.iter().any(|w| w.abs() > 20.)
                || p.interval != if p.adviser.is_null() { 2. } else { 0.5 }
            {
                return Err("Invalid learned policy".into());
            }
        }
        if let Some(path) = &r.auto_path {
            if path.len() > 24
                || path.iter().any(|c| match *c {
                    Command::Wing { slot } => slot >= 4,
                    Command::Midline { slot } => slot >= 8,
                    Command::Wait { seconds } => !(0.0..=15.).contains(&seconds),
                    Command::Move { x, y } => {
                        !(0.5..=W / 2. - 0.5).contains(&x) || !(0.5..=H - 0.5).contains(&y)
                    }
                    _ => false,
                })
            {
                return Err("Invalid autonomous command".into());
            }
        }
        Ok(())
    }
    fn mutate(r: &mut Robot, d: &Robot, generation: u32, rng: &mut Random) {
        if r.learned_crystal_policy.is_some() && generation % 4 == 0 {
            r.learned_crystal_policy = None;
            r.crystal_tuning = None;
            return;
        }
        if r.learned_crystal_policy.is_none() && generation % 3 != 1 {
            let mut t = r.crystal_tuning.unwrap_or([0.5, 0.35, 0.5]);
            let k = rng.index(3);
            if let Some(other) = d.crystal_tuning
                && rng.draw() < 0.3
            {
                t[k] = other[k]
            }
            t[k] = (t[k] + (rng.draw() - 0.5) * 0.8).clamp(0., 1.);
            r.crystal_tuning = Some(t);
            return;
        }
        let p = r.learned_crystal_policy.get_or_insert_with(|| Policy {
            version: 1,
            episodes: 0,
            interval: 0.5,
            adviser: r.crystal_tuning.map_or(json!("default"), |t| json!(t)),
            weights: (0..520)
                .map(|k| {
                    if k % 40 == 39 {
                        1.
                    } else {
                        (rng.draw() - 0.5) * 0.002
                    }
                })
                .collect(),
        });
        r.crystal_tuning = None;
        for _ in 0..8 {
            let k = rng.index(520);
            if let Some(d) = &d.learned_crystal_policy
                && rng.draw() < 0.25
            {
                p.weights[k] = d.weights[k]
            }
            p.weights[k] = (p.weights[k] + (rng.draw() - 0.5) * 2.).clamp(-20., 20.)
        }
        p.episodes += 36
    }
}
