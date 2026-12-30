use super::*;
pub fn mines(r: f64, s: usize) -> [V; 3] {
    from_fn(|k| {
        if k == 2 {
            return world(v(W - r - 0.35, H - 3.05), s);
        }
        let a = [-0.85, 0.85][k];
        let mut push = r * 0.85;
        loop {
            let p = v(
                W - (1.11 + a * 0.866 + push * 0.5),
                H - (0.64 - a * 0.5 + push * 0.866),
            );
            push += 0.02;
            if push >= 1.
                || (p.y <= H - r - 0.04
                    && p.x <= W - r - 0.04
                    && field().solids.iter().all(|o| o.p.dist(p) >= o.r + r + 0.03))
            {
                return world(p, s);
            }
        }
    })
}
pub fn targets(r: &Robot, s: usize) -> [V; 4] {
    let rad = r.size * 0.5;
    let reach = (r.shot_range * 0.8).min(2.2);
    from_fn(|k| {
        let angle = [-42_f64, 0., 42., -80.][k].to_radians();
        let p = if r.shot_range < 2.2 {
            v(rad + 0.04, CL.y + [-1., 1.][k % 2] * (rad + 0.03).max(0.44))
        } else {
            v(
                (rad + 0.35).max(reach * angle.cos()),
                (1.563 + rad).max(CL.y + reach * angle.sin()),
            )
        };
        world(p, s)
    })
}
pub fn cave(p: V, r: f64) -> bool {
    let x = (p.x - CAVE.x).abs();
    let y = (p.y - CAVE.y).abs();
    let a = 1.443 * 0.9238795325112867 + r;
    x * 0.9238795325112867 + y * 0.3826834323650898 < a
        && y * 0.9238795325112867 + x * 0.3826834323650898 < a
}
pub fn mine(p: V, r: f64) -> bool {
    (W - p.x) * 0.5 + (H - p.y) * 0.866025 < 1.11 + r
}
pub fn climb(p: V, r: f64) -> bool {
    p.x > 1.351 - r && p.x < 5.129 + r && p.y < 1.463 + r
}
pub fn zone(p: V, r: f64) -> bool {
    cave(p, r) || mine(p, r) || climb(p, r) || p.x < 0.22 + r && (p.y - CL.y).abs() < 0.82 + r
}
impl State<'_> {
    pub fn drive(
        &mut self,
        i: usize,
        goal: V,
        label: &'static str,
        reach: f64,
        final_speed: f64,
    ) -> bool {
        let b = &mut self.bots[i];
        let path = &mut self.paths[i];
        let g = self.graphs[i];
        let direct = label == "Lining up with rung";
        let limit = match label {
            "Intaking" => 1.6,
            "Driving to pass" if final_speed == 0. => 2.2,
            _ => f64::INFINITY,
        };
        let p = b.p();
        if path.len == 0 || b.body.goal.is_none_or(|old| old.dist(goal) > 0.2) {
            if direct {
                path.direct(goal)
            } else {
                g.route(p, goal, path)
            }
            b.body.goal = Some(goal);
        }
        let mut delta = path.point(g, p) - p;
        if path.step + 1 == path.len && delta.len() <= reach {
            b.body.want = V::ZERO;
            b.stalled = 0.;
            return true;
        }
        if p.dist(b.stall) < 0.12 {
            b.stalled += DT;
            if b.stalled > 1.5 && self.t >= b.sidestep {
                b.stalled = 0.;
                if direct {
                    path.direct(goal)
                } else {
                    g.route(p, goal, path)
                }
                b.body.goal = Some(goal);
                b.blocked.get_or_insert(self.t);
                b.sidestep = self.t + 0.75;
                b.dir = if (i % 3 + (self.t * 2.).round() as usize) % 2 == i / 3 {
                    -1.
                } else {
                    1.
                };
                delta = path.points[0] - p;
            }
        } else {
            b.stalled = 0.;
            b.stall = p
        }
        let remaining = delta.len() + path.remaining();
        let speed = limit.min(b.body.speed).min(
            (final_speed * final_speed + 1.6 * b.body.accel * (remaining - reach * 0.5).max(0.))
                .sqrt(),
        );
        if self.t < b.sidestep {
            delta = delta + delta.perp() * (0.75 * b.dir)
        }
        b.body.want = delta.unit() * speed;
        b.body.driving = !direct;
        b.action = label;
        false
    }
    pub fn move_all(&mut self) {
        let field = field();
        self.history[self.frame % 5] = self
            .bots
            .map(|b| (b.body.p, b.body.vel, b.load.is_some(), b.body.docked));
        let old = self.history[self.frame.saturating_sub(4) % 5];
        self.frame += 1;
        let late = (self.frame.min(4) as f64) * DT;
        let mut views: [[Driver; 6]; 2] = from_fn(|side| {
            from_fn(|j| {
                let mut b = self.bots[j].body;
                if b.side == side {
                    if !b.driving {
                        b.goal = None
                    }
                    Driver {
                        b,
                        fixed: b.docked || !b.driving && b.pace < 0.3,
                        ..Default::default()
                    }
                } else {
                    let (p, vel, load, fixed) = old[j];
                    b.p = field.clamp(p + vel * late, b.r);
                    b.vel = vel;
                    b.goal = Some(world(if load { CAVE } else { MINE }, b.side));
                    Driver {
                        b,
                        fixed,
                        guessed: true,
                        ..Default::default()
                    }
                }
            })
        });
        for (i, b) in self.bots.iter_mut().enumerate() {
            if b.body.docked {
                continue;
            }
            if b.body.driving {
                let view = &mut views[i / 3];
                for j in team(1 - i / 3) {
                    let o = &mut view[j];
                    b.shadow[j] = if b.body.pace < 0.5 * b.body.speed
                        && b.p().dist(o.b.p) < b.body.r + o.b.r + 0.9
                    {
                        (b.shadow[j] + DT).min(1.4)
                    } else {
                        (b.shadow[j] - 2. * DT).max(0.)
                    };
                    o.ignore = b.mark == Some(j) || b.shadow[j] > 0.7 && !o.fixed
                }
                b.body.want = steer(i, view, field, DT, 0.15)
            }
            // Steering round somebody must not end in a foul for crossing the midline.
            if self.t < 15. {
                let room = W / 2. - b.body.r - world(b.p(), i / 3).x;
                let limit = (1.6 * b.body.accel * room.max(0.)).sqrt();
                let ahead = if i < 3 { 1. } else { -1. };
                b.body.want.x = (b.body.want.x * ahead).min(limit) * ahead;
            }
            b.body.advance(DT, self.record);
            field.contain(&mut b.body);
        }
        for i in 0..6 {
            for j in i + 1..6 {
                let (left, right) = self.bots.split_at_mut(j);
                let a = &mut left[i];
                let b = &mut right[0];
                if (a.p() - b.p()).sq() >= (a.body.r + b.body.r + 0.12).powi(2) {
                    let link = &mut self.links[i][j];
                    link.quiet += DT;
                    if link.quiet > 0.6 {
                        link.pin = [0.; 2]
                    }
                    continue;
                }
                let Some(n) = field.resolve(&mut a.body, &mut b.body, 0.6) else {
                    continue;
                };
                if i / 3 == j / 3 {
                    continue;
                }
                for bot in [a, b] {
                    bot.bumped = self.t;
                    if bot.load.is_some() {
                        bot.blocked.get_or_insert(self.t);
                    }
                }
                let mut link = self.links[i][j];
                link.quiet = 0.;
                self.contact(i, j, n, 0, &mut link);
                self.contact(j, i, n * (-1.), 1, &mut link);
                self.links[i][j] = link;
            }
        }
    }
    pub fn foul(&mut self, i: usize, points: i32, rule: &str) {
        let s = &mut self.sides[1 - i / 3];
        s.credit += points;
        s.score += points;
        self.bots[i].fouls += 1;
        if self.record {
            self.emit(i, &format!("{rule} · {points} pts to opponent"))
        }
    }
    pub(super) fn contact(&mut self, i: usize, j: usize, n: V, k: usize, link: &mut Link) {
        let off = self.bots[i];
        let victim = self.bots[j].body;
        if off.mark == Some(j) && victim.pace < 0.45 && !victim.docked {
            link.pin[k] += DT;
            link.last[k] = self.t;
            if link.pin[k] > 1.8 && self.t > off.backoff {
                self.bots[i].backoff = self.t + 1.8
            }
            if link.pin[k] > 3. {
                self.foul(i, 5, "G418 pin");
                link.pin[k] = 0.
            }
        } else if self.t - link.last[k] > 0.5 {
            link.pin[k] = 0.
        }
        if self.t - link.called < 4. {
            return;
        }
        let p = world(victim.p, j / 3);
        let at = world(off.p(), j / 3);
        if self.t < 15. {
            if world(off.p(), i / 3).x - off.body.r > W / 2. + 0.0254 {
                link.called = self.t;
                self.foul(i, 15, "G403 AUTO contact")
            }
        } else if victim.docked || self.t >= 138. && climb(p, victim.r) {
            link.called = self.t;
            self.foul(i, 15, "Climb Zone protection")
        } else if cave(p, -victim.r)
            || climb(p, -victim.r)
            || zone(world(victim.p - n * victim.r, j / 3), 0.)
                && (zone(at, 0.) || off.body.vel.dot(victim.p - off.p()) > 0.15)
        {
            link.called = self.t;
            if zone(at, 0.) || self.referee.draw() <= 0.5 {
                self.foul(i, 5, "Protected Zone contact")
            }
        }
    }
    pub fn defend(&mut self, i: usize) {
        let b = self.bots[i];
        let s = i / 3;
        let foe = 1 - s;
        let r = b.body.r;
        let p = b.p();
        let choke = b.act == Choke;
        let escape = |o: Bot, d: f64, side: f64| {
            let dir = (p - o.p()).unit();
            o.p() + dir * (r + o.body.r + d) + dir.perp() * side
        };
        if b.act == Guard {
            let carrier = team(foe).find(|&j| {
                let o = self.bots[j];
                o.stone
                    || self.t >= 138.
                        && o.load.is_none()
                        && !o.body.docked
                        && o.body.pace < 0.5
                        && o.p().dist(world(CAVE, foe)) < 1.571 + o.body.r
            });
            self.bots[i].mark = carrier;
            let at = carrier.map_or(world(v(W / 2. - 0.7, JEWEL.y), s), |j| {
                if self.t < b.backoff {
                    escape(self.bots[j], 1.8, 0.6)
                } else {
                    (self.bots[j].p() + JEWEL) * 0.5
                }
            });
            if self.drive(
                i,
                field().clamp(at, r + 0.05),
                "Defending JEWELRY",
                0.12,
                1.5,
            ) {
                self.bots[i].action = "Guarding JEWELRY"
            }
            return;
        }
        if b.mark.is_none() || self.t >= b.next_mark {
            let mut best = f64::NEG_INFINITY;
            self.bots[i].mark = None;
            for j in team(foe) {
                let o = self.bots[j];
                if o.body.docked {
                    continue;
                }
                let x = world(o.p(), foe).x;
                let bound = if choke {
                    (if x > 4.126 { 2. } else { -1. }) + 0.5 * flag(o.load.is_none())
                } else {
                    flag(o.load.is_some()) * 2. + flag(o.body.staged) * 1.1 + 0.6 * flag(x < 5.626)
                };
                let val = bound
                    - o.p().dist(p) * 0.3
                    - 2. * flag(team(s).any(|k| k != i && self.bots[k].mark == Some(j)))
                    + 0.7 * flag(b.mark == Some(j));
                if val > best {
                    best = val;
                    self.bots[i].mark = Some(j)
                }
            }
            self.bots[i].next_mark = self.t + 0.6;
        }
        let Some(j) = self.bots[i].mark else {
            self.bots[i].action = "Watching";
            return;
        };
        let o = self.bots[j];
        let q = world(o.p(), foe);
        let z = o.body.r + 0.55;
        let mut target = if self.t >= 138. && climb(world(p, foe), r + 0.2) {
            v(world(p, foe).x, 1.963 + r)
        } else if self.t < b.backoff {
            world(escape(o, 2.2, 0.8), foe)
        } else if mine(q, z) {
            v(W - 2.75, 6.15)
        } else if cave(q, z) {
            v(CAVE.x + 2.45, CAVE.y)
        } else if climb(q, z) {
            v(3.25, 2.3)
        } else if zone(q, z) {
            v(1.45, CL.y)
        } else {
            let goal = if o.load.is_none() {
                MINE
            } else if q.x < 2.8 {
                CL
            } else {
                CAVE
            };
            let dir = (goal - q).unit();
            let spacing = r + o.body.r - 0.05;
            let mut d = spacing;
            let mut pos = goal;
            while d < goal.dist(q) {
                let test = q + dir * d;
                if world(p, foe).dist(test) / b.body.speed <= (d - spacing) / o.body.speed + 0.1 {
                    pos = test;
                    break;
                }
                d += 0.4
            }
            pos
        };
        if choke && q.x < W - 4.126 && o.load.is_none() && self.t >= b.backoff {
            target = v(W - 2.85, 6.05)
        }
        if cave(target, r + 0.25) {
            target = CAVE + (target - CAVE).unit() * (1.793 + r)
        }
        if mine(target, r + 0.25) {
            target.x = W - 1.95;
            target.y = target.y.min(6.75)
        }
        if climb(target, r + 0.25) {
            target.y = 1.813 + r
        }
        if target.x < 0.62 + r && (target.y - CL.y).abs() < 1.07 + r {
            target.x = 0.67 + r
        }
        if self.t >= b.replan {
            self.paths[i].len = 0;
            self.bots[i].replan = self.t + 0.25
        }
        if self.drive(
            i,
            field().clamp(world(target, foe), r + 0.05),
            if choke {
                "Guarding MINE lane"
            } else {
                "Defending"
            },
            0.06,
            1.5,
        ) {
            self.bots[i].action = "Defending"
        }
    }
}
