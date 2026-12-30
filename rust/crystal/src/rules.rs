use super::*;
impl State<'_> {
    fn award(&mut self, i: usize, n: i32) {
        let s = &mut self.sides[i / 3];
        s.score += n;
        self.bots[i].points += n;
        if self.t < 18. {
            self.bots[i].auto += n
        }
    }
    fn crystal_points(&mut self, i: usize, n: i32, auto: bool) {
        self.award(i, n);
        let s = &mut self.sides[i / 3];
        if auto { s.auto += n } else { s.tele += n }
    }
    fn drop_piece(&mut self, p: V, color: usize) {
        let mut p = field().clamp(p, 0.25);
        for s in 0..2 {
            let c = world(CAVE, s);
            if p.dist(c) < 1.421 {
                p = c + (p - c).unit() * 1.471
            }
        }
        self.floor.push(Piece {
            id: self.ids,
            p,
            color,
            staged: false,
        });
        self.ids += 1;
    }
    fn launch(&mut self, i: usize, aim: V, speed: f64, pass: bool, hit: bool) {
        let b = &mut self.bots[i];
        let p = b.p();
        let color = b.load.take().unwrap();
        self.air.push(Flight {
            piece: Piece {
                id: self.ids,
                p,
                color,
                staged: false,
            },
            i,
            aim,
            start: self.t,
            land: self.t + p.dist(aim) / speed + 0.12,
            pass,
            hit,
        });
        self.ids += 1;
        b.act = NoneYet;
        b.reset();
        self.paths[i].len = 0;
    }
    fn process(&mut self) {
        for k in (0..self.chute.len()).rev() {
            let (t, s, c) = self.chute[k];
            if self.t >= t {
                self.sides[s].stock[c] += 1;
                self.chute.remove(k);
            }
        }
        for k in (0..self.air.len()).rev() {
            if self.t < self.air[k].land {
                continue;
            }
            let f = self.air.remove(k);
            let i = f.i;
            let s = i / 3;
            let c = f.piece.color;
            if f.pass {
                self.drop_piece(f.aim, c)
            } else if f.hit {
                let side = &mut self.sides[s];
                side.class += 1;
                self.bots[i].scored += 1;
                self.bots[i].classifier += 1;
                if f.start < 15. {
                    side.c.auto_classifier += 1
                } else {
                    side.c.classifier += 1
                }
                self.crystal_points(i, 1, f.start < 15.);
                self.chute.push((self.t + 1., s, c));
                self.emit(i, "CLASSIFIER +1")
            } else if self.bots[i].shot.draw() < 0.08 {
                self.out += 1
            } else {
                let shot = &mut self.bots[i].shot;
                let p = v(0.6 + shot.draw() * 1.6, CL.y + (shot.draw() - 0.5) * 2.);
                self.drop_piece(world(p, s), c)
            }
        }
    }
    fn fetch(&mut self, i: usize, k: usize, label: &'static str) {
        let p = self.floor[k];
        let b = self.bots[i];
        if b.p().dist(p.p) > b.body.r + 0.14 {
            self.drive(i, p.p, label, 0.05, 2.);
            self.bots[i].elapsed = 0.;
            return;
        }
        self.drive(i, p.p, "Intaking", 0.05, 0.);
        let b = &mut self.bots[i];
        b.elapsed += DT;
        if b.elapsed >= self.robots[i].intake {
            self.floor.remove(k);
            b.load = Some(p.color);
            b.collected += 1;
            b.act = NoneYet;
            b.elapsed = 0.;
            b.target = None;
            self.paths[i].len = 0;
            if region(p.p, i / 3) == 2 {
                b.stolen += 1;
                self.emit(i, "Stole opposing wing CRYSTAL")
            }
        }
    }
    fn load(&mut self, i: usize) {
        let s = i / 3;
        let r = self.robots[i];
        let b = self.bots[i];
        if b.lane.is_none_or(|k| k == 2) && b.p().dist(world(MINE, s)) <= 4. {
            self.bots[i].lane = Some(self.spot(i, true, None).unwrap_or(2))
        }
        if !self.drive(
            i,
            self.mine_spot(i),
            "Driving to MINE",
            if b.elapsed > 0. { 0.24 } else { 0.14 },
            0.,
        ) {
            self.bots[i].elapsed = 0.;
            return;
        }
        let b = &mut self.bots[i];
        if b.lane.is_none_or(|k| k == 2) {
            b.action = "Waiting";
            return;
        }
        b.body.face = Some(if s == 0 { 0.25 } else { 0.75 } * std::f64::consts::PI);
        b.action = "Loading MINE";
        b.elapsed += DT;
        if b.elapsed < r.mine_time {
            return;
        }
        let side = self.sides[s];
        let race = r.role == "Classifier" && side.class <= self.sides[1 - s].class + 3;
        let color = (0..4)
            .rev()
            .filter(|&c| side.stock[c] > 0)
            .max_by_key(|&c| {
                let lv = if race {
                    0
                } else {
                    (0..12)
                        .filter(|&k| {
                            COLOR[k] == c && level(k) <= r.max_cave_level && side.poles[k] < 4
                        })
                        .map(level)
                        .max()
                        .unwrap_or(0)
                };
                (lv, side.stock[c])
            });
        if let Some(c) = color {
            self.sides[s].stock[c] -= 1;
            b.load = Some(c);
            b.collected += 1;
            b.act = NoneYet;
            b.elapsed = 0.;
            b.lane = None;
            self.paths[i].len = 0
        }
    }
    fn place(&mut self, i: usize, lv: usize) {
        let s = i / 3;
        let r = self.robots[i];
        let b = self.bots[i];
        if b.pole.is_none_or(|k| self.sides[s].poles[k] >= 4) {
            self.bots[i].pole = self
                .best_pole(i, lv, None)
                .or_else(|| self.best_pole(i, 1, None));
            self.bots[i].blocked = None;
            self.paths[i].len = 0
        } else if self.t - b.bumped > 0.5 {
            self.bots[i].blocked = None
        } else if b.blocked.is_some_and(|t| self.t - t > 1.) && !b.body.staged {
            self.bots[i].pole = self
                .best_pole(i, lv, b.pole)
                .or_else(|| self.best_pole(i, 3 - lv, b.pole));
            self.paths[i].len = 0;
            self.bots[i].blocked = None
        }
        let Some(k) = self.bots[i].pole else {
            self.bots[i].act = Shoot;
            self.bots[i].elapsed = 0.;
            return;
        };
        let at = self.approach(i, k);
        let high = k < 4;
        if !(b.body.staged && b.p().dist(at) < 0.45)
            && !self.drive(
                i,
                at,
                if high {
                    "Driving to CAVE L2"
                } else {
                    "Driving to CAVE L1"
                },
                0.22,
                0.,
            )
        {
            self.bots[i].elapsed = 0.;
            self.bots[i].body.staged = false;
            return;
        }
        let b = &mut self.bots[i];
        b.body.face = Some((pole(k, s) - b.p()).angle());
        b.advance_work(self.t);
        b.action = if high {
            "Placing CAVE L2"
        } else {
            "Placing CAVE L1"
        };
        if b.elapsed < r.alignment + r.place_time {
            return;
        }
        let color = b.load.take().unwrap();
        let matched = COLOR[k] == color;
        b.reset();
        b.act = NoneYet;
        self.paths[i].len = 0;
        if b.shot.draw() < r.place_accuracy {
            let side = &mut self.sides[s];
            side.poles[k] += 1;
            side.matched[k] += matched as i32;
            b.scored += 1;
            b.cave[high as usize] += 1;
            let auto = self.t < 18.;
            let count = match (high, auto) {
                (true, true) => &mut side.c.auto_l2,
                (true, false) => &mut side.c.cave_l2,
                (false, true) => &mut side.c.auto_l1,
                _ => &mut side.c.cave_l1,
            };
            *count += 1;
            let pts = 2 + high as i32 + auto as i32 + matched as i32;
            self.crystal_points(i, pts, auto);
            if self.record {
                self.emit(
                    i,
                    &format!(
                        "CAVE L{}{} +{pts}",
                        level(k),
                        if matched { " color match" } else { "" }
                    ),
                )
            }
        } else {
            b.missed += 1;
            let p = b.p() + v(b.shot.draw() - 0.5, b.shot.draw() - 0.5) * 0.4;
            self.drop_piece(p, color);
            self.emit(i, "Missed CAVE placement")
        }
    }
    fn shoot(&mut self, i: usize) {
        let r = self.robots[i];
        let b = self.bots[i];
        let shoot = r.shot_range >= 2.2;
        if b.spot.is_none()
            || b.blocked.is_some_and(|t| self.t - t > 1.)
                && self.t - b.bumped < 0.5
                && !b.body.staged
        {
            self.bots[i].spot = Some(self.targets[i][self.spot(i, false, b.spot).unwrap_or(0)]);
            self.bots[i].blocked = None;
            self.paths[i].len = 0;
        }
        if !self.drive(
            i,
            self.bots[i].spot.unwrap(),
            "Driving to CLASSIFIER",
            0.2,
            0.,
        ) {
            self.bots[i].elapsed = 0.;
            self.bots[i].body.staged = false;
            return;
        }
        let b = &mut self.bots[i];
        let goal = world(CL, i / 3);
        b.body.face = Some((goal - b.p()).angle());
        b.advance_work(self.t);
        b.action = if shoot {
            "Shooting CLASSIFIER"
        } else {
            "Placing CLASSIFIER"
        };
        if b.elapsed
            < r.alignment
                + if shoot {
                    1. / r.throughput
                } else {
                    r.place_time * 0.7
                }
        {
            return;
        }
        let hit = b.shot.draw()
            < if shoot {
                r.shot(b.p().dist(goal))
            } else {
                r.place_accuracy
            };
        if !hit {
            b.missed += 1
        }
        self.launch(i, goal, if shoot { 12. } else { 6. }, false, hit)
    }
    fn gemstone(&mut self, i: usize) {
        let s = i / 3;
        let r = self.robots[i];
        let b = self.bots[i];
        let (at, label, reach) = if b.stone {
            (JEWEL, "Carrying GEMSTONE to JEWELRY", 0.413 + b.body.r)
        } else {
            (self.sides[s].gem, "Driving for GEMSTONE", 1.351 + b.body.r)
        };
        if !self.drive(i, at, label, reach, 0.) {
            self.bots[i].elapsed = 0.;
            return;
        }
        let b = &mut self.bots[i];
        b.body.face = Some((at - b.p()).angle());
        if self.winner != Some(s) {
            b.action = "Waiting for ENDGAME";
            return;
        }
        b.elapsed += DT;
        b.action = if b.stone {
            "Scoring GEMSTONE"
        } else {
            "Picking GEMSTONE"
        };
        if b.elapsed < r.alignment + r.gemstone_time * 0.5 {
            return;
        }
        b.elapsed = 0.;
        self.paths[i].len = 0;
        let side = &mut self.sides[s];
        if !b.stone {
            side.stone = "held";
            b.stone = true;
            self.emit(i, "Picked up GEMSTONE");
            return;
        }
        b.stone = false;
        b.act = NoneYet;
        if b.luck.draw() < r.gemstone_chance {
            b.scored += 1;
            b.scored_stone = true;
            side.stone = "jewelry";
            side.gem = JEWEL;
            side.c.gemstone += 1;
            self.award(i, 30);
            self.emit(i, "GEMSTONE scored in JEWELRY +30")
        } else {
            b.missed += 1;
            side.stone = "floor";
            side.gem = field().clamp(
                b.p() + v(b.shot.draw() - 0.5, b.shot.draw() - 0.5) * 0.4,
                0.25,
            );
            self.emit(i, "GEMSTONE placement slipped")
        }
    }
    fn climb(&mut self, i: usize) {
        let s = i / 3;
        let r = self.robots[i];
        if r.climbs() && self.bots[i].rung.is_none() {
            self.bots[i].rung = self.free_rung(i);
            self.bots[i].elapsed = 0.;
            self.bots[i].body.staged = false;
            self.paths[i].len = 0
        }
        let Some(k) = self.bots[i].rung else {
            if self.drive(i, world(v(3.2, 2.1), s), "Parking", 0.2, 0.) {
                self.bots[i].action = "Parked"
            }
            return;
        };
        if !self.bots[i].body.staged {
            if !self.drive(i, rung(k, s, true), "Returning to CAVE EXIT", 0.14, 0.) {
                return;
            }
            self.bots[i].body.staged = true;
            self.paths[i].len = 0
        }
        if !self.drive(i, rung(k, s, false), "Lining up with rung", 0.08, 0.) {
            return;
        }
        let b = &mut self.bots[i];
        b.body.face = Some(-std::f64::consts::FRAC_PI_2);
        if self.t < 138. {
            b.action = "Waiting for ENDGAME";
            return;
        }
        b.action = "Climbing";
        b.elapsed += DT;
        if b.elapsed >= r.alignment + r.dock_time {
            b.elapsed = 0.;
            if b.luck.draw() < r.dock_chance {
                b.body.docked = true;
                self.sides[s].climbed += 1;
                self.award(i, 20);
                self.emit(i, "Exited the Cave +20")
            } else {
                self.emit(i, "Climb attempt slipped")
            }
        }
    }
    fn perform(&mut self, i: usize) {
        let b = self.bots[i];
        let s = i / 3;
        match b.act {
            Load => self.load(i),
            Wing | Mid | Steal => {
                if let Some(k) = self.floor.iter().position(|p| Some(p.id) == b.target) {
                    self.fetch(
                        i,
                        k,
                        if b.act == Steal {
                            "Stealing CRYSTAL"
                        } else {
                            "Collecting"
                        },
                    )
                } else if b.act == Wing
                    && let Some(f) = self.air.iter().find(|f| f.pass && f.i / 3 == s)
                {
                    self.drive(i, f.aim, "Receiving pass", 0.2, 1.);
                } else {
                    self.bots[i].act = NoneYet
                }
            }
            Upper => self.place(i, 2),
            Lower => self.place(i, 1),
            Shoot => self.shoot(i),
            Ferry => {
                let r = self.robots[i];
                let at = b.spot.unwrap_or_else(|| self.ferry_spot(i));
                self.bots[i].spot = Some(at);
                let x = world(b.p(), s).x;
                let rolling = x <= W - 4.226 - b.body.r;
                if !self.drive(
                    i,
                    at,
                    "Driving to pass",
                    0.09,
                    if rolling { 0. } else { 1. },
                ) && !rolling
                {
                    self.bots[i].elapsed = 0.;
                    return;
                }
                let b = &mut self.bots[i];
                let aim = world(PASS, s);
                b.body.face = Some((aim - b.p()).angle());
                b.elapsed += DT;
                b.action = "Passing";
                if b.elapsed < r.alignment + 0.25 || x > W - 4.126 - b.body.r {
                    return;
                }
                let (sn, cs) = (b.shot.draw() * std::f64::consts::TAU).sin_cos();
                let far = b.shot.draw().sqrt() * (0.35 + (1. - r.pass_accuracy) * 2.8);
                b.passed += 1;
                self.launch(
                    i,
                    field().clamp(aim + v(cs * 1.3, sn) * far, 0.4),
                    10.,
                    true,
                    true,
                )
            }
            Mark | Choke | Guard => self.defend(i),
            Stone => self.gemstone(i),
            Climb => self.climb(i),
            NoneYet => {}
        }
    }
    fn auto(&mut self, i: usize) {
        let s = i / 3;
        let b = self.bots[i];
        let Some(&cmd) = self.schedule[i].get(b.cmd) else {
            self.bots[i].action = "AUTO complete";
            return;
        };
        let done = match cmd {
            Command::Wait { seconds } => {
                self.bots[i].elapsed += DT;
                self.bots[i].action = "Waiting";
                self.bots[i].elapsed >= seconds
            }
            Command::Move { x, y } => self.drive(i, world(v(x, y), s), "Driving", 0.2, 1.),
            Command::Cave | Command::Classifier => {
                if b.load.is_some() {
                    if matches!(cmd, Command::Cave) {
                        self.place(i, self.robots[i].max_cave_level)
                    } else {
                        self.shoot(i)
                    }
                }
                self.bots[i].load.is_none()
            }
            Command::Wing { slot } | Command::Midline { slot } => {
                let mid = matches!(cmd, Command::Midline { .. });
                let id = if mid { 8 + slot } else { s * 4 + slot };
                let p = staged(id);
                let d = b.p().dist(p);
                if b.load.is_some() {
                    true
                } else if let Some(k) = self.floor.iter().position(|q| q.id == id && q.staged) {
                    if d < b.body.r + 0.14 && b.elapsed == 0. && !b.checked {
                        self.bots[i].checked = true;
                        if self.bots[i].luck.draw() > 0.88 {
                            self.floor[k].staged = false;
                            self.emit(i, "AUTO pickup missed")
                        }
                    }
                    if self.floor[k].staged {
                        let label = if mid {
                            "Racing midline"
                        } else {
                            "Collecting wing"
                        };
                        if d <= b.body.r + 0.16 {
                            self.fetch(i, k, label)
                        } else {
                            self.drive(
                                i,
                                if mid {
                                    world(v(W / 2. - b.body.r - 0.04, p.y), s)
                                } else {
                                    p
                                },
                                label,
                                0.06,
                                1.5,
                            );
                        }
                        self.bots[i].load.is_some()
                    } else {
                        true
                    }
                } else if d < 1.5 {
                    true
                } else {
                    self.drive(i, p, "Racing midline", 1.4, 2.);
                    false
                }
            }
        };
        if done {
            let b = &mut self.bots[i];
            b.cmd += 1;
            b.checked = false;
            b.reset();
            self.paths[i].len = 0
        }
    }
    pub fn tick(&mut self, tick: usize) {
        self.t = tick as f64 * DT;
        let auto = tick < 300;
        let tele = (360..3060).contains(&tick);
        if tick == 300 {
            for i in 0..6 {
                let b = &mut self.bots[i];
                b.reset();
                b.act = NoneYet;
                b.target = None;
                self.paths[i].len = 0
            }
        }
        if tick == 2760 {
            for b in &mut self.bots {
                if !b.body.docked {
                    b.next = 0.
                }
            }
            let [a, b] = self.sides;
            let w = if a.class != b.class {
                usize::from(a.class < b.class)
            } else if a.score != b.score {
                usize::from(a.score < b.score)
            } else {
                usize::from(self.order.draw() >= 0.5)
            };
            self.winner = Some(w);
            self.emit(
                w * 3,
                if w == 0 {
                    "Endgame: Red unlocked GEMSTONE"
                } else {
                    "Endgame: Blue unlocked GEMSTONE"
                },
            )
        }
        self.process();
        if tele && tick % 5 == 0 {
            for s in 0..2 {
                let mid = self.floor.iter().any(|p| region(p.p, s) > 0);
                self.teams[s].update(
                    self.t,
                    self.sides[s].class - self.sides[1 - s].class,
                    mid,
                    &self.bots[team(s)],
                )
            }
        }
        let flip = self.order.draw() < 0.5;
        for k in 0..6 {
            let i = if flip { 5 - k } else { k };
            let r = self.robots[i];
            let b = &mut self.bots[i];
            b.body.want = V::ZERO;
            b.body.face = None;
            b.body.driving = false;
            if b.body.docked {
                b.body.vel = V::ZERO;
                b.body.pace = 0.;
                b.action = "Climbed"
            } else if self.t >= b.fails && self.t < b.fails + r.recovery {
                if b.stone {
                    b.stone = false;
                    self.sides[i / 3].stone = "floor";
                    self.sides[i / 3].gem = b.p()
                }
                b.action = "Recovering";
                b.body.staged &= b.rung.is_some()
            } else if auto {
                if r.auto {
                    self.auto(i)
                } else {
                    b.action = "AUTO disabled"
                }
            } else if tele {
                self.decide(i);
                self.perform(i)
            } else {
                b.action = if tick < 360 { "Transition" } else { "Final" };
                b.body.staged &= b.rung.is_some()
            }
        }
        if auto || tele {
            self.move_all()
        } else {
            for b in &mut self.bots {
                b.body.vel = V::ZERO;
                b.body.pace = 0.
            }
        }
        if auto {
            for i in 0..6 {
                let b = self.bots[i];
                let x = world(b.p(), i / 3).x;
                if !b.left && (x - 4.126).abs() > b.body.r + 0.05 {
                    self.bots[i].left = true;
                    self.sides[i / 3].leave += 2;
                    self.award(i, 2)
                }
                let crossed = x - b.body.r > W / 2. + 0.0254;
                if crossed && !b.crossed {
                    self.foul(i, 15, "G403 AUTO midline")
                }
                self.bots[i].crossed = crossed;
            }
        }
        self.t = (tick + 1) as f64 * DT;
        if tick == 3119 {
            self.process()
        }
    }
}
