//! Candidate actions with observations, and the fixed manual comparison controller.
use crate::{field::*, world::*};
use sim_core::*;
pub const F: usize = 23;
pub const FEATURES: [&str; F] = [
    "eta", "slack", "points", "quantity", "time_left", "late", "auto", "endgame", "own_stacks", "enemy_stacks",
    "threshold", "reserve", "same_job", "race", "again", "hopper", "holds_ball", "bonus", "lead", "tank_fill",
    "ability", "same_target", "partner_balls",
];
/// Refresh the part of the observation shared by all candidates of one decision.
pub fn observe(g: &mut World, side: usize) {
    g.base = base(g, side);
    g.stacks = [g.stack(0), g.stack(1)];
}
/// The observation shared by all candidates of one side.
pub fn base(g: &World, side: usize) -> [f64; F] {
    let mut x = [0.; F];
    common(g, side, &mut x);
    x
}
fn eta(k: &Spec, d: f64) -> f64 {
    let ramp = k.speed / k.accel;
    if d < k.speed * ramp { 2. * (d / k.accel).sqrt() } else { d / k.speed + ramp }
}
pub fn phase_end(t: f64) -> f64 {
    if t < AUTO { AUTO } else if t < END { END } else { LAST }
}
fn common(g: &World, side: usize, x: &mut [f64; F]) {
    let t = g.t;
    x[4] = 1. - t / LAST * 2.;
    x[5] = ((t - 100.) / 15.).clamp(-1., 1.);
    x[6] = g.auto() as u8 as f64;
    x[7] = g.endgame() as u8 as f64;
    x[8] = g.stack(side).iter().sum::<usize>() as f64 / 12.;
    x[9] = g.stack(1 - side).iter().sum::<usize>() as f64 / 12.;
    x[11] = (g.reserve(side) as f64 / 150.).min(1.);
    x[17] = if g.active[side] > t { 1. } else if g.bonus[side] > 0 { 0.5 } else { 0. };
    let s = g.score();
    x[18] = ((s[side] - s[1 - side]) / 60.).clamp(-1., 1.);
    x[19] = g.tank[side] as f64 / 100.;
}
pub fn add(g: &mut World, i: usize, act: usize, id: usize, p: V, qty: f64) {
    let c = Candidate { act, id, p, qty, x: g.base };
    let x = robot_x(g, i, &c, g.bots[i].form);
    g.push(Candidate { x, ..c })
}
/// Observations for a robot's candidate. `c.x` holds the shared base. `form` is the referee's hidden pace
/// of this robot. The coach passes 1, the rated pace.
pub fn robot_x(g: &World, i: usize, c: &Candidate, form: f64) -> [f64; F] {
    let side = i / 3;
    let b = &g.bots[i];
    let Candidate { act, id, p, qty, mut x } = *c;
    let d = b.b.p.dist(p) * if graph().visible(b.b.p, p) { 1. } else { 1.2 };
    let work = match act {
        FLOOR_BALL => b.k.pick,
        LOW..=HIGH => b.k.dunk[act - LOW],
        FLOOR_ELEC => qty / b.k.intake,
        BOX_BALL => g.rules.feed,
        BOX_ELEC => g.rules.pour,
        OWN_TANK | ENEMY_TANK | RESERVE => 0.35 + qty / if id == 1 { b.k.shot } else { b.k.dump },
        BONUS_TANK => 0.35 + qty / b.k.dump,
        THROW => 0.8,
        _ => 0.,
    };
    let e = if act < 2 { 0. } else { eta(&b.k, d) + work * form };
    x[0] = (e / 6. - 1.).clamp(-1., 1.);
    x[1] = ((phase_end(g.t) - g.t - e) / 10.).clamp(-1., 1.);
    let mut points = match act {
        LOW..=HIGH => g.hoop_points(act - LOW) * if g.active[side] > g.t + e { 2. } else { 1. },
        OWN_TANK if g.auto() => qty * 0.5,
        OWN_TANK if g.endgame() => qty / 3.,
        _ => 0.,
    };
    if g.auto() && !b.exited && poly(w(side, p), if b.auto_zone == 0 { &DUNK_ZONE[..] } else { &TANK_ZONE[..] }) > R {
        points += 6.
    }
    x[2] = (points / 20.).min(1.);
    x[3] = match act {
        FLOOR_ELEC | BOX_ELEC | OWN_TANK..=RESERVE => (qty / 90.).min(1.),
        _ => qty,
    };
    let goes = |n: usize| (n as f64 + qty >= 100.) as u8 as f64;
    x[10] = match act {
        LOW..=HIGH if !g.auto() => (g.stack(side)[act - LOW] + 1 == CAP[act - LOW]) as u8 as f64,
        OWN_TANK if !g.auto() && !g.endgame() => goes(g.tank[side]),
        ENEMY_TANK => goes(g.tank[1 - side]),
        BONUS_TANK => goes(g.sink % 100),
        _ => 0.,
    };
    if act == ENEMY_TANK {
        x[19] = g.tank[1 - side] as f64 / 100.
    } else if act == BONUS_TANK {
        x[19] = (g.sink % 100) as f64 / 100.
    }
    let made = if act < 2 { side * 3..i } else { side * 3..side * 3 + 3 };
    for j in made {
        if j == i {
            continue;
        }
        let o = &g.bots[j];
        let a = if act < 2 { o.last } else { o.job.act };
        if a == act {
            x[12] += 0.5;
            if o.job.id == id {
                x[21] = 1.
            }
        }
        x[22] += o.ball.is_some() as u8 as f64 * 0.5;
    }
    let foe = (0..3).map(|k| g.bots[3 - side * 3 + k].b.p.dist(p)).fold(f64::INFINITY, f64::min);
    x[13] = if act < 2 { 0. } else { ((foe - d) / 6.).clamp(-1., 1.) };
    x[14] = (b.last == act || b.job.act == act) as u8 as f64;
    x[15] = (b.elec as f64 / 90.).min(1.);
    x[16] = b.ball.is_some() as u8 as f64;
    x[20] = match act {
        PRE_BALL | LOW..=HIGH => (b.k.hit[1] - 0.92) * 15. + (1.1 - b.k.dunk[1]) * 2.,
        PRE_ELEC | FLOOR_ELEC | BOX_ELEC | OWN_TANK..=RESERVE => (b.k.cap - 65.) / 25.,
        _ => (b.k.speed - 4.) * 2.,
    }
    .clamp(-1., 1.);
    x
}
/// Every feasible action and target. Only rules, hardware or missing resources remove one.
pub fn robot_candidates(g: &mut World, i: usize) {
    let side = i / 3;
    observe(g, side);
    let t = g.t;
    let (ball, elec, k, back) = (g.bots[i].ball.is_some(), g.bots[i].elec, g.bots[i].k, g.bots[i].back);
    if ball {
        for h in 0..3 {
            if g.counts(side, h) {
                add(g, i, LOW + h, 0, w(side, DOCK[h]), 1.)
            }
        }
        let here = g.bots[i].b.p;
        let d = here.dist(w(side, FRONT));
        if k.throw && (3. ..11.5).contains(&d) {
            add(g, i, THROW, 0, here, 1.)
        }
    } else {
        for n in 0..30 {
            if matches!(g.balls[n].at, At::Floor | At::Flight(_)) {
                add(g, i, FLOOR_BALL, n, g.balls[n].p, 1.)
            }
        }
        let have = g.balls.iter().filter(|b| matches!(b.at, At::Human(s, _, _) if s == side)).count();
        if have > 0 {
            add(g, i, BOX_BALL, 0, w(side, STATION[0]), (have as f64 / 6.).min(1.))
        }
    }
    let room = k.cap as usize - elec;
    if room > 0 {
        for b in 0..BLOCKS {
            if g.blocks[b] >= 4 {
                let (mut p, mut n) = (V::ZERO, 0.);
                for y in 0..3 {
                    for x in 0..3 {
                        let c = (b / 11 * 3 + y) * NX + b % 11 * 3 + x;
                        let m = g.cells[c] as f64;
                        p = p + cell_at(c) * m;
                        n += m
                    }
                }
                add(g, i, FLOOR_ELEC, b, p * (1. / n), n.min(room as f64))
            }
        }
        if g.human[side].elec > 0 && t < POUR_BY {
            add(g, i, BOX_ELEC, 0, w(side, STATION[0]), (room as f64).min(45.))
        }
    }
    if elec > 0 {
        let q = elec as f64;
        let mouth = |s: usize, r: f64| w(s, TANK + v(0.866, -0.5) * r);
        for far in 0..if k.shot > 0. { 2 } else { 1 } {
            let r = [1.14, 3.1][far];
            add(g, i, OWN_TANK, far, mouth(side, r), q);
            if g.rules.sabotage && !g.auto() && !g.endgame() {
                add(g, i, ENEMY_TANK, far, mouth(1 - side, r), q)
            }
            add(g, i, RESERVE, far, w(side, [v(1.7, 5.75), v(4.6, 4.9)][far]), q)
        }
        if g.sink < 300 {
            let p = BONUS + (g.bots[i].b.p - BONUS).unit() * 1.14;
            add(g, i, BONUS_TANK, 0, p, q)
        }
    }
    for j in 3 - side * 3..6 - side * 3 {
        // Shadowing across the line in AUTO would be a G04 foul.
        if !g.auto() && t >= back && !safe(1 - side, g.bots[j].b.p) {
            let q = (g.bots[j].ball.is_some() as u8 as f64 + g.bots[j].elec as f64 / 60.).min(1.);
            add(g, i, SHADOW, j, g.bots[j].b.p, q)
        }
    }
    for (n, p) in WAITS.into_iter().enumerate() {
        add(g, i, WAIT, n, w(side, p), n as f64 / 3.)
    }
}
fn human(g: &mut World, side: usize, act: usize, qty: f64) {
    let c = Candidate { act, id: 0, p: w(side, BOX), qty, x: g.base };
    let x = human_x(g, side, &c);
    g.push(Candidate { x, ..c })
}
/// Observations for a human or button candidate. `c.x` holds the shared base.
pub fn human_x(g: &World, side: usize, c: &Candidate) -> [f64; F] {
    let mut x = c.x;
    let p = w(side, BOX);
    let mut foe: f64 = 9.;
    let mut own: f64 = 9.;
    for (i, b) in g.bots.iter().enumerate() {
        let d = b.b.p.dist(p);
        if i / 3 != side {
            foe = foe.min(d);
            continue;
        }
        own = own.min(d);
        if d < 1.25 {
            x[21] = 1.;
            if b.ball.is_none() {
                x[16] = 1.
            }
            x[15] = x[15].max((b.k.cap - b.elec as f64) / 90.)
        }
        x[22] += b.ball.is_some() as u8 as f64 / 3.;
        if b.ball.is_some() && w(side, b.b.p).dist(DOCK[2]) < 3. {
            x[12] += 1. / 3.
        }
    }
    x[13] = ((foe - own) / 6.).clamp(-1., 1.);
    x[0] = (own / 6. - 1.).clamp(-1., 1.);
    x[1] = ((POUR_BY - g.t) / 30.).clamp(-1., 1.);
    x[3] = c.qty;
    x
}
pub fn human_candidates(g: &mut World, side: usize) {
    observe(g, side);
    let t = g.t;
    let pours = g.human[side].elec.div_ceil(50);
    let (mut ready, mut waiting, mut soon) = (0, 0, f64::INFINITY);
    for b in &g.balls {
        if let At::Human(s, r, d) = b.at {
            if s == side {
                waiting += 1;
                soon = soon.min(d);
                ready += (r <= t) as usize
            }
        }
    }
    // Duties under the 60 s limit and G21 come before the choice.
    let must_pour = pours > 0 && t < POUR_BY - g.rules.pour * 1.1 && t > POUR_BY - 1.5 - pours as f64 * (g.rules.pour * 1.1 + 0.1);
    let must_feed = ready > 0 && soon - t < waiting as f64 * (g.rules.feed * 1.1 + 0.1) + 1.5;
    if must_pour {
        return human(g, side, POUR, pours as f64 / 5.);
    }
    if must_feed {
        return human(g, side, FEED, waiting as f64 / 12.);
    }
    if pours > 0 && t < POUR_BY - g.rules.pour * 1.1 {
        human(g, side, POUR, pours as f64 / 5.)
    }
    if ready > 0 {
        human(g, side, FEED, waiting as f64 / 12.)
    }
    human(g, side, HUMAN_WAIT, 0.)
}
pub fn button_candidates(g: &mut World, side: usize) {
    observe(g, side);
    let n = g.stack(side);
    let room = (0..3).map(|k| (CAP[k] - n[k]) as f64 * g.hoop_points(k)).sum::<f64>() / 48.;
    human(g, side, PRESS, room);
    human(g, side, BUTTON_WAIT, room);
}
/// Choices in the manual controller that the tactic comparisons vary.
#[derive(Clone, Debug)]
pub struct Tactic {
    /// Robots that start with electrolytes.
    pub elec_starts: usize,
    /// Do not begin own clears after this time.
    pub clear_until: f64,
    pub clear_stack: usize,
    /// Time to begin keeping electrolytes for the endgame.
    pub hoard: f64,
    pub hoarders: usize,
    /// Time to begin the enemy tank attack. Beyond the match means never.
    pub sabotage: f64,
    pub bonus: f64,
    pub shadow: f64,
    pub throw: bool,
    /// Time for loaded robots to gather at the tank.
    pub stage: f64,
}
impl Default for Tactic {
    fn default() -> Self {
        Self {
            elec_starts: 1, clear_until: 80., clear_stack: 12, hoard: 70., hoarders: 3, sabotage: 100., bonus: 0.,
            shadow: 0., throw: false, stage: 200.,
        }
    }
}
/// All that the manual rules may read besides the candidate. Robots are those of the own side.
pub struct Facts {
    pub t: f64,
    pub stacks: [[usize; 3]; 2],
    pub tank: [usize; 2],
    pub elec: [usize; 3],
    pub ball: [bool; 3],
    pub at: [V; 3],
}
impl Facts {
    pub fn new(g: &World, side: usize, stacks: [[usize; 3]; 2]) -> Self {
        let own = &g.bots[side * 3..side * 3 + 3];
        Self {
            t: g.t,
            stacks,
            tank: g.tank,
            elec: std::array::from_fn(|j| own[j].elec),
            ball: std::array::from_fn(|j| own[j].ball.is_some()),
            at: std::array::from_fn(|j| own[j].b.p),
        }
    }
    fn auto(&self) -> bool {
        self.t < AUTO - 1e-9
    }
    fn endgame(&self) -> bool {
        self.t >= END - 1e-9
    }
}
pub fn manual(g: &World, side: usize, c: &Candidate, k: &Tactic) -> f64 {
    judge(&Facts::new(g, side, g.stacks), side, c, k)
}
/// Expected points per second from the paper estimates.
pub fn judge(g: &Facts, side: usize, c: &Candidate, k: &Tactic) -> f64 {
    let t = g.t;
    let x = &c.x;
    let e = (x[0] + 1.) * 6. + 0.4;
    let left = phase_end(t) - t;
    let n = g.stacks[side];
    let total: usize = n.iter().sum();
    let own = g.tank[side] as f64;
    let shared = if x[21] > 0. { 0.3 } else { 1. };
    let ball_value = if g.auto() { 11. } else {
        let next = if n[0] < 6 || n[1] < 4 { 4.5 } else { 8. };
        let finish = if t > 85. { 5. } else { 0. };
        if total + (x[22] * 2.) as usize >= 12 { 0.8 } else { next + finish }
    };
    let clear = !g.auto() && t < k.clear_until;
    let need = clear && (total >= k.clear_stack || own > 0. && total >= 6);
    let elec_value = if g.auto() {
        if left > e + 3. { 0.45 } else { 0.05 }
    } else if g.endgame() {
        if left > e + 2. { 0.32 } else { 0. }
    } else if t > k.hoard {
        0.33 * ((t - k.hoard + 10.) / (END - k.hoard)).min(1.)
    } else {
        0.12 + (total as f64 / 12.) * 0.2
    };
    let robots = g.elec.iter().filter(|&&n| n >= 40).count();
    match c.act {
        PRE_BALL => if c.id == 0 { 1. + x[20] * 0.2 } else { 0. },
        PRE_ELEC => {
            let had = g.elec.iter().filter(|&&n| n == 50).count();
            if c.id == 1 && had < k.elec_starts { 2. } else { 0. }
        }
        LOW..=HIGH => {
            if e > left && (g.auto() || g.endgame()) {
                return 0.;
            }
            (x[2] * 20. + if x[10] > 0. && t > 85. { 15. } else { 0. }) / e * if x[21] > 0. { 0.5 } else { 1. }
        }
        FLOOR_BALL => {
            let to = c.p.dist(w(side, DOCK[2])) / 3.6 + 1.6;
            let time = e + to;
            if time > left && (g.auto() || g.endgame()) {
                return if g.auto() { x[2] * 20. / e } else { 0. };
            }
            let race = if x[13] < -0.2 { 0.5 } else { 1. };
            let enter = safe(1 - side, c.p) && c.p.dist(w(1 - side, BOX)) > 3.2;
            (ball_value * race * if enter { 0.3 } else { 1. } + if g.auto() { x[2] * 20. } else { 0. }) / time * shared
        }
        BOX_BALL => ball_value / (e + 5.) * shared * 0.9,
        THROW => {
            let open = (0..3).any(|j| !g.ball[j] && w(side, g.at[j]).dist(FRONT) < 5.);
            if k.throw && open && !g.endgame() { 1.6 } else { 0. }
        }
        FLOOR_ELEC | BOX_ELEC => {
            let trip = c.p.dist(w(side, TANK)) / 3.6 + 1.5;
            let had = if c.act == BOX_ELEC { 0.9 } else { 1. };
            let hoard = t > k.hoard && !g.endgame() && robots >= k.hoarders && x[15] < 0.4;
            let small = if c.qty < 12. { 0.6 } else { 1. };
            elec_value * c.qty * had * small / (e + trip) * shared * if hoard { 0.2 } else { 1. }
        }
        OWN_TANK => {
            if g.auto() || g.endgame() {
                let qty = c.qty.min((left - e + c.qty / 15.).max(0.) * 15.);
                return qty * x[2].max(0.01).min(0.5 * c.qty / 20.) / x[2].max(0.01) * if g.auto() { 0.5 } else { 0.33 } / e * if c.id == 1 { 0.75 } else { 1. };
            }
            if need { 30. * (c.qty / 100.).min(1. - own / 100.).max(0.1) / e + 0.3 } else { 0. }
        }
        ENEMY_TANK => {
            let theirs = g.stacks[1 - side];
            let fill = theirs.iter().sum::<usize>() as f64;
            let team: usize = g.elec.iter().sum();
            let can = g.tank[1 - side] + team >= 100;
            if t >= k.sabotage && can && fill >= 6. && e < left { 5. * fill / e } else { 0. }
        }
        BONUS_TANK => if k.bonus > 0. && t < 95. && !g.auto() { k.bonus * c.qty / 60. / e } else { 0. },
        RESERVE => 0.,
        SHADOW => k.shadow * x[3] * if x[21] > 0. { 0. } else { 1. },
        WAIT => {
            let full = x[15] * 90. > 40.;
            let spot = if x[16] > 0. { 0 } else if full && t > 60. { 1 } else { 3 };
            0.05 + if c.id == spot { 0.05 } else { 0. } + if c.id == 1 && full && t > k.stage && t < END { 1.6 } else { 0. } + if g.auto() { x[2] * 20. / e } else { 0. }
        }
        POUR => {
            let robot = x[15] > 0.3;
            if robot { 2. } else if t > 45. { 0.5 } else { 0. }
        }
        FEED => if x[16] > 0. { 3. } else if g.auto() { 0.6 } else if t > END - 10. { 1. } else { 0.1 },
        HUMAN_WAIT => 0.3,
        PRESS => if x[12] >= 0.6 && c.qty > 0.3 || t > 118. { 1. } else { 0. },
        BUTTON_WAIT => 0.5,
        _ => 0.,
    }
}
