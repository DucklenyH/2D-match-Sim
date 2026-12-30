use super::*;
struct Survey {
    best: [Option<Piece>; 3],
    near: [f64; 3],
    count: [usize; 3],
    incoming: Option<V>,
    passes: f64,
    receivers: f64,
    risk: f64,
}
impl State<'_> {
    pub fn mine_spot(&self, i: usize) -> V {
        self.mines[i][self.bots[i].lane.unwrap_or(1)]
    }
    pub fn spot(&self, i: usize, mine: bool, avoid: Option<V>) -> Option<usize> {
        let b = self.bots[i];
        let mut low = f64::INFINITY;
        let mut best = None;
        let n = if mine || self.robots[i].shot_range < 2.2 {
            2
        } else {
            4
        };
        for k in 0..n {
            let p = if mine {
                self.mines[i][k]
            } else {
                self.targets[i][k]
            };
            if team(i / 3).any(|j| {
                let o = self.bots[j];
                let claim = if mine && o.act == Load {
                    o.lane.filter(|&l| l < 2).map(|l| self.mines[j][l])
                } else if !mine && o.act == Shoot {
                    o.spot
                } else {
                    None
                };
                j != i && claim.is_some_and(|q| p.dist(q) < o.body.r + b.body.r + 0.1)
            }) {
                continue;
            }
            let cost = p.dist(b.p()) + 3. * flag(avoid.is_some_and(|q| q.dist(p) < 0.3));
            if cost < low {
                low = cost;
                best = Some(k)
            }
        }
        best
    }
    pub fn approach(&self, i: usize, k: usize) -> V {
        let p = world(CAVE, i / 3);
        p + (pole(k, i / 3) - p).unit() * (1.251 + self.bots[i].body.r)
    }
    pub fn best_pole(&self, i: usize, lv: usize, avoid: Option<usize>) -> Option<usize> {
        let b = self.bots[i];
        let s = i / 3;
        let mut best = None;
        let mut low = f64::INFINITY;
        let open = |k: usize| level(k) == lv && self.sides[s].poles[k] < 4;
        let matched = avoid.is_none() && (0..12).any(|k| open(k) && b.load == Some(COLOR[k]));
        for k in 0..12 {
            let same = b.load == Some(COLOR[k]);
            if !open(k) || matched && !same {
                continue;
            }
            let at = self.approach(i, k);
            let mut cost = 25. * flag(avoid == Some(k))
                + 10. * flag(!same)
                + b.p().dist(pole(k, s)) * 0.5
                + self.sides[s].poles[k] as f64 * if same { -0.35 } else { 0.15 };
            for j in team(s) {
                if j == i {
                    continue;
                }
                let o = self.bots[j];
                if o.pole == Some(k) {
                    cost += 18.
                } else if o.pole.map_or(
                    o.body.pace < 0.5 && o.p().dist(at) < b.body.r + o.body.r + 0.12,
                    |l| self.approach(j, l).dist(at) < b.body.r + o.body.r + 0.12,
                ) {
                    cost += 10.
                }
            }
            if cost < low {
                low = cost;
                best = Some(k)
            }
        }
        best
    }
    pub fn free_rung(&self, i: usize) -> Option<usize> {
        (0..3)
            .filter(|&k| !team(i / 3).any(|j| j != i && self.bots[j].rung == Some(k)))
            .min_by(|&a, &b| {
                let d = |k| self.bots[i].p().dist(rung(k, i / 3, true));
                d(a).total_cmp(&d(b))
            })
    }
    pub fn ferry_spot(&self, i: usize) -> V {
        let b = self.bots[i];
        let p = world(b.p(), i / 3);
        world(
            v(p.x.min(W - 4.326 - b.body.r), p.y.clamp(0.9, H - 0.9)),
            i / 3,
        )
    }
    fn survey(&self, i: usize) -> Survey {
        let b = self.bots[i];
        let s = i / 3;
        let mut a = Survey {
            best: [None; 3],
            near: [f64::INFINITY; 3],
            count: [0; 3],
            incoming: None,
            passes: 0.,
            receivers: 0.,
            risk: 0.,
        };
        let mut own = None;
        for &p in &self.floor {
            let k = region(p.p, s);
            a.count[k] += 1;
            let d = b.p().dist(p.p);
            if b.target == Some(p.id) {
                own = Some(p)
            }
            if d < a.near[k]
                && !team(s).any(|j| {
                    j != i
                        && self.bots[j].target == Some(p.id)
                        && self.bots[j].p().dist(p.p) < d + 1.
                })
            {
                a.near[k] = d;
                a.best[k] = Some(p)
            }
        }
        if let Some(p) = own {
            let k = region(p.p, s);
            let d = b.p().dist(p.p);
            if d < a.near[k] + 1.
                && !team(s).any(|j| {
                    j != i && self.bots[j].target == Some(p.id) && self.bots[j].p().dist(p.p) < d
                })
            {
                a.near[k] = d;
                a.best[k] = Some(p)
            }
        }
        for f in &self.air {
            if f.pass && f.i / 3 == s {
                a.incoming.get_or_insert(f.aim);
                a.passes = (a.passes + 0.5).min(1.)
            }
        }
        for (j, o) in self.bots.iter().enumerate() {
            if o.body.docked || o.action == "Recovering" || o.load.is_some() {
                continue;
            }
            if j / 3 != s {
                a.risk = a.risk.max(1. - o.p().dist(world(PASS, s)) / 6.)
            } else if j != i
                && !o.defending()
                && !matches!(o.act, Climb | Wing)
                && world(o.p(), s).x < 6.126
            {
                a.receivers += 0.5
            }
        }
        a
    }
    fn can_gem(&self, i: usize) -> bool {
        let s = i / 3;
        let b = self.bots[i];
        self.winner.map_or(
            self.t >= 132. && self.sides[s].class > self.sides[1 - s].class,
            |w| w == s,
        ) && self.sides[s].stone == "peg"
            && self.robots[i].gem()
            && b.load.is_none()
            && !b.stone
            && !team(s).any(|j| j != i && (self.bots[j].act == Stone || self.bots[j].stone))
    }
    fn losing(&self, s: usize) -> bool {
        self.winner.map_or(
            self.t >= 133. && self.sides[s].class < self.sides[1 - s].class,
            |w| w != s,
        ) && self.sides[1 - s].stone != "jewelry"
    }
    pub fn decide(&mut self, i: usize) {
        let b = self.bots[i];
        let s = i / 3;
        let r = self.robots[i];
        let side = self.sides[s];
        let free = b.load.is_none() && !b.stone;
        if b.body.staged
            && b.elapsed > 0.
            && (b.rung.is_some() || b.load.is_some() && matches!(b.act, Upper | Lower | Shoot))
        {
            return;
        }
        if self.t < b.next
            && match b.act {
                NoneYet => false,
                Stone => b.stone || self.can_gem(i),
                Guard => self.losing(s),
                Climb => true,
                Load => free && side.stock.iter().sum::<i32>() > 0,
                Wing | Mid | Steal => {
                    free && (self.floor.iter().any(|p| Some(p.id) == b.target)
                        || b.act == Wing && self.air.iter().any(|f| f.pass && f.i / 3 == s))
                }
                Mark | Choke => free,
                _ => b.load.is_some(),
            }
        {
            return;
        }
        let a = self.survey(i);
        let allowed = [
            free && side.stock.iter().sum::<i32>() > 0,
            free && (a.best[0].is_some() || a.incoming.is_some()),
            free && a.best[1].is_some(),
            free && a.best[2].is_some(),
            b.load.is_some() && r.max_cave_level >= 2 && side.poles[..4].iter().any(|&n| n < 4),
            b.load.is_some() && side.poles[4..].iter().any(|&n| n < 4),
            b.load.is_some(),
            b.load.is_some() && r.pass_accuracy > 0. && world(b.p(), s).x > 6.799,
            free,
            free && !team(s).any(|j| j != i && self.bots[j].act == Choke),
            self.can_gem(i) || b.stone,
            self.losing(s) && free,
            self.t >= 131. && self.free_rung(i).is_some(),
        ];
        let (act, interval) = if let Some(policy) = &r.learned_crystal_policy {
            let advice = if policy.adviser.is_null() {
                NoneYet
            } else {
                let tuning = policy
                    .adviser
                    .as_array()
                    .filter(|t| t.len() == 3)
                    .map(|t| from_fn(|k| t[k].as_f64().unwrap_or(0.5)));
                self.adaptive(i, &a, &allowed, tuning)
            };
            let features = self.features(i, &a);
            let mut best = f64::NEG_INFINITY;
            let mut act = NoneYet;
            for (k, weights) in policy.weights.as_chunks::<40>().0.iter().enumerate() {
                if !allowed[k] {
                    continue;
                }
                let mut score = if b.act == ACTIONS[k] { weights[38] } else { 0. };
                for f in 0..38 {
                    score += features[f] * weights[f]
                }
                if ACTIONS[k] == advice {
                    score += weights[39]
                }
                if score > best {
                    act = ACTIONS[k];
                    best = score
                }
            }
            (act, policy.interval)
        } else {
            (self.adaptive(i, &a, &allowed, r.crystal_tuning), 0.5)
        };
        let b = &mut self.bots[i];
        if act != b.act {
            b.reset();
            self.paths[i].len = 0;
            b.target = None;
            b.mark = None;
            b.rung = None;
            b.lane = None;
        }
        b.act = act;
        if act != NoneYet {
            self.decisions[i][act as usize] += 1
        }
        b.next = self.t + interval;
        if matches!(act, Wing | Mid | Steal) {
            b.target = a.best[act as usize - 1].map(|p| p.id)
        }
    }
    fn features(&self, i: usize, a: &Survey) -> [f64; 38] {
        let s = i / 3;
        let b = self.bots[i];
        let ally = self.sides[s];
        let foe = self.sides[1 - s];
        let left = 153. - self.t;
        let near = |d: f64| 1. - (d / 10.).min(1.);
        let open = |lv| {
            let mut n = 0.;
            let mut same = false;
            for k in 0..12 {
                if level(k) == lv && ally.poles[k] < 4 {
                    n += 1.;
                    same |= Some(COLOR[k]) == b.load
                }
            }
            n /= if lv == 2 { 4. } else { 8. };
            (
                n,
                if b.load.is_none() {
                    n * 0.5
                } else {
                    flag(same)
                },
            )
        };
        let (l2, m2) = open(2);
        let (l1, m1) = open(1);
        let mut count = [0.; 7];
        for j in team(s) {
            if j == i {
                continue;
            }
            let o = self.bots[j];
            for (k, test) in [
                o.load.is_some(),
                o.act == Shoot,
                matches!(o.act, Upper | Lower),
                o.defending(),
                o.act == Ferry,
                o.act == Climb || o.body.docked,
                o.act == Stone || o.stone,
            ]
            .into_iter()
            .enumerate()
            {
                count[k] += 0.5 * flag(test)
            }
        }
        let r = self.robots[i];
        [
            1.,
            world(b.p(), s).x / W,
            b.p().y / H,
            left / 135.,
            ((138. - self.t) / 120.).max(0.),
            (1. - left / 20.).max(0.),
            flag(self.t >= 138.),
            ((ally.score - foe.score) as f64 / 50.).clamp(-1., 1.),
            (ally.class as f64 / 25.).min(1.),
            (foe.class as f64 / 25.).min(1.),
            ((ally.class - foe.class) as f64 / 10.).clamp(-1., 1.),
            flag(self.winner == Some(s) && ally.stone != "jewelry"),
            flag(self.winner == Some(1 - s) && foe.stone != "jewelry"),
            l2,
            l1,
            m2,
            m1,
            (a.count[0] as f64 / 4.).min(1.),
            (a.count[1] as f64 / 8.).min(1.),
            (a.count[2] as f64 / 4.).min(1.),
            near(a.near[0]),
            near(a.near[1]),
            near(a.near[2]),
            near(b.p().dist(self.mine_spot(i))),
            count[0],
            count[1],
            count[2],
            count[3],
            count[4],
            count[5],
            count[6],
            a.passes,
            a.receivers,
            a.risk,
            team(1 - s).filter(|&j| self.bots[j].load.is_some()).count() as f64 / 3.,
            near(
                team(1 - s)
                    .map(|j| b.p().dist(self.bots[j].p()))
                    .fold(f64::INFINITY, f64::min),
            ),
            flag(r.max_cave_level >= 2),
            flag(r.gem()),
        ]
    }
    fn adaptive(
        &self,
        i: usize,
        a: &Survey,
        allowed: &[bool; 13],
        tuning: Option<[f64; 3]>,
    ) -> Act {
        let s = i / 3;
        let b = self.bots[i];
        let p = b.p();
        let r = self.robots[i];
        let t = self.t;
        let left = 153. - t;
        let end = t >= 138.;
        let [focus, defence, ferry] = tuning.unwrap_or([0.5, 0.35, 0.5]);
        let can = |act: Act| allowed[act as usize];
        let seconds = |q| p.dist(q) * 1.08 / r.cruise();
        let allies = || team(s).filter(|&j| j != i).map(|j| &self.bots[j]);
        if b.act == Climb && can(Climb) && r.climbs() {
            return Climb;
        }
        if b.stone {
            let held = p.dist(JEWEL) > 0.593 + b.body.r
                && team(1 - s).any(|j| {
                    let o = self.bots[j];
                    p.dist(o.p()) < b.body.r + o.body.r + 0.4 && o.p().dist(JEWEL) < p.dist(JEWEL)
                });
            let need = seconds(rung(1, s, true)) + r.alignment + r.dock_time + 1.2;
            return if held && left <= need && left > need - 1.2 && can(Climb) && r.climbs() {
                Climb
            } else {
                Stone
            };
        }
        let group = &self.teams[s];
        let slot = i % 3;
        let guards = match group.plan.lost {
            Lost::Own => r.endgame == "Defend jewelry" || defence > 0.65,
            Lost::Guard => group.guard == slot,
            _ => false,
        };
        if can(Stone) && left >= 4.2 && r.endgame != "None" && (end || group.runner == Some(slot)) {
            return Stone;
        }
        if can(Guard) && guards && !allies().any(|o| o.act == Guard) {
            return Guard;
        }
        if end
            && left
                <= r.return_at
                    .max(seconds(rung(0, s, true)) + 2. * (r.alignment + r.dock_time) + 1.5)
            && !(b.load.is_some() && b.body.staged)
            && can(Climb)
            && r.climbs()
        {
            return Climb;
        }
        let race = group.jobs[slot] == Job::Race && group.racing;
        let weights = match group.jobs[slot] {
            Job::Flex => None,
            Job::Cave => Some([1.35, 0.45, 0., 1., 1., 0.]),
            Job::Race if !race => Some([1.35, 0.45, 0., 1., 1., 0.]),
            Job::Race => Some([0.75, 1.3, 0., 1., 1., 0.]),
            Job::Feed => Some([0.8, 0.8, 6., 2.2, 0.6, 0.]),
            Job::Defend => Some([1., 1., 0., 0.3, 0.3, 9.]),
        };
        let weight = |k: usize, default| weights.map_or(default, |w| w[k]);
        let mut best = f64::NEG_INFINITY;
        let mut pick = NoneYet;
        let mut offer = |act, value: f64| {
            let value = if b.act == act {
                value * if b.load.is_some() { 1.6 } else { 1.25 }
            } else {
                value
            };
            if value > best {
                pick = act;
                best = value
            }
        };
        let mine = self.mine_spot(i);
        let diff = self.sides[s].class - self.sides[1 - s].class;
        if let Some(color) = b.load {
            for (act, lv) in [(Upper, 2), (Lower, 1)] {
                if can(act)
                    && let Some(k) = self.best_pole(i, lv, None)
                {
                    let at = self.approach(i, k);
                    let pts = if lv == 2 {
                        if COLOR[k] == color { 4. } else { 2.85 }
                    } else {
                        2. + flag(COLOR[k] == color)
                    };
                    let cycle =
                        seconds(at) + r.alignment + r.place_time + at.dist(mine) / r.cruise();
                    offer(
                        act,
                        pts * r.place_accuracy / cycle
                            * weight(
                                0,
                                match r.role.as_str() {
                                    "Classifier" => 0.85,
                                    "Cave cycler" => {
                                        if lv == 2 {
                                            1.35
                                        } else {
                                            1.3
                                        }
                                    }
                                    _ => 1.,
                                },
                            ),
                    )
                }
            }
            let at = self.targets[i][self.spot(i, false, None).unwrap_or(0)];
            let (acc, handle) = if r.shot_range >= 2.2 {
                (r.shot(at.dist(world(CL, s))), 1. / r.throughput)
            } else {
                (r.place_accuracy, r.place_time * 0.7)
            };
            let cycle = seconds(at) + r.alignment + handle + at.dist(mine) / r.cruise();
            let going = |side| {
                team(side)
                    .filter(|&j| {
                        let o = self.bots[j];
                        j != i
                            && o.load.is_some()
                            && if side == s {
                                o.act == Shoot
                            } else {
                                world(o.p(), side).x < 2.8 && o.p().y < 4.4
                            }
                    })
                    .count() as i32
            };
            let ahead = (diff + going(s) - going(1 - s)) as f64;
            let spread = (1. + (138. - t).max(0.) / 12.).sqrt();
            let swing = 30. * (self.teams[0].skill + self.teams[1].skill);
            let bonus = if 138. - t > cycle * 0.5 {
                2. * focus * swing * (-0.5 * (ahead / spread).powi(2)).exp() / (spread * 2.507)
            } else {
                0.
            };
            offer(
                Shoot,
                (1. + if race && !end { bonus.max(4.) } else { bonus }) * acc / cycle
                    * weight(
                        1,
                        match r.role.as_str() {
                            "Classifier" => 1.45,
                            "Cave cycler" => 0.65,
                            _ => 1.,
                        },
                    ),
            );
            let pieces = a.count[1] + a.count[2] > 0;
            if can(Ferry)
                && left > 16.
                && a.receivers > 0.
                && a.passes < 1.
                && (pieces || r.role == "Feeder" || ferry >= 0.75)
            {
                let at = self.ferry_spot(i);
                let cycle = seconds(at)
                    + r.alignment
                    + r.place_time * 0.5
                    + 1.4
                    + if pieces {
                        1.4
                    } else {
                        at.dist(mine) / r.cruise()
                    };
                let mul = weight(
                    2,
                    if r.role == "Feeder" {
                        2.2
                    } else if pieces {
                        1.
                    } else {
                        0.45
                    },
                );
                if mul > 0. {
                    offer(
                        Ferry,
                        2.4 * ferry * r.pass_accuracy * (1. - a.risk * 0.8) / cycle * mul,
                    )
                }
            }
            return pick;
        }
        let in_time = |at: V, handling: f64| {
            !r.climbs()
                || left > 40.
                || (p.dist(at) + (at.dist(world(CAVE, s)) - 1.171).min(at.dist(world(CL, s)) - 2.))
                    * 1.15
                    / r.cruise()
                    + handling
                    + r.alignment
                    + r.place_time.min(1. / r.throughput)
                    + (r.return_at - 2.).max(2. * (r.alignment + r.dock_time) + 2.5)
                    < left
        };
        let mut option = false;
        for k in 0..3 {
            if let Some(piece) = a.best[k]
                && in_time(piece.p, r.intake)
            {
                let worth = [1.15, 1., if r.role == "Balanced" { 1. } else { 1.05 }][k];
                offer(
                    ACTIONS[1 + k],
                    worth * 3.5 / (seconds(piece.p) + r.intake + 2.2)
                        * if k > 0 { weight(3, 1.) } else { 1. },
                );
                option = true
            }
        }
        if a.best[0].is_none()
            && let Some(pass) = a.incoming
        {
            offer(Wing, 3.8 / (seconds(pass) + 1.5));
            option = true
        }
        if can(Load) && in_time(mine, r.mine_time) {
            offer(
                Load,
                3.4 * weight(4, if r.role == "Feeder" { 0.7 } else { 1. })
                    / (seconds(mine) + r.mine_time + 2.2),
            );
            option = true
        }
        if !option && can(Climb) && r.climbs() && (end || !guards && group.runner != Some(slot)) {
            return Climb;
        }
        if !end {
            let guard = weights.map_or(if r.role == "Defense" { 1.45 } else { 0.12 }, |w| {
                w[5] * 0.16
            }) * (0.25 + 1.5 * defence)
                * if allies().any(Bot::defending) {
                    0.3
                } else {
                    1.
                }
                * if diff <= 2 { 1.2 } else { 0.9 }
                * if left < 22. { 0.4 } else { 1. };
            let travellers = team(1 - s)
                .filter(|&j| {
                    let o = self.bots[j];
                    !o.body.docked && o.load.is_none() && world(o.p(), 1 - s).x > 4.126
                })
                .count();
            if guard > 0. {
                offer(
                    if can(Choke) && travellers >= 2 {
                        Choke
                    } else {
                        Mark
                    },
                    guard,
                )
            }
        }
        if pick != NoneYet {
            pick
        } else if can(Climb) {
            Climb
        } else {
            Mark
        }
    }
}
