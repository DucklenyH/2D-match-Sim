//! Defender pressure, opposing traffic and passes that can be touched. Off by default (`TRIAL_PRESSURE=1` turns it on),
//! and then nothing here runs. Every rule holds for both colours and for every controller. No rule asks whether an
//! alliance passes or cycles.
//!
//! What a driver knows of an opponent is its position, velocity and held note, `react` seconds late, carried forward in a
//! straight line. Referees count pins aloud, so the count itself is public.
use crate::{field::*, world::*};
use sim_core::*;

/// Height of a robot too tall for the stage (the limit is 1.22 m) and of one that drives under it (0.71 m clearance).
const TALL: f64 = 1.15;
const LOW: f64 = 0.65;
/// Height at which a note leaves the shooter, and its outer radius.
const LAUNCH: f64 = 0.5;
const RING: f64 = 0.18;
const G: f64 = 9.81;
/// Steps over which ground speed is measured.
const PACED: usize = 5;
/// The choke between the far stage leg and the wall, on the way out of the source (frame of the defended alliance).
pub const EXIT: V = v(11.6, 1.5);
/// Assumed pace of an opponent under way.
const PACE: f64 = 4.2;
/// Where a defender expects the opponent to go: in front of its speaker, or its source.
const SCORE: V = v(2.2, 5.555);
const LOAD: V = v(14.6, 1.4);
/// Room a defender means to leave around a protected place, and the pin count at which it lets go. Getting 1.8 m away
/// takes another 1.5 seconds of the five.
const ROOM: f64 = 0.3;
const COUNT: f64 = 3.;
/// A defender that was passed still leans on an opponent this close.
const LEAN: f64 = 2.5;
/// Within this distance a defender is busy with that opponent, touching or not.
const ON: f64 = 1.6;
/// Attribution of lost time: an opponent this close at the time.
const CLOSE: f64 = 3.;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pressure {
    pub on: bool,
    /// Seconds before a driver sees what an opponent did.
    pub react: f64,
    /// How much harder a robot that stands its ground is to move than one that is driving. 1: no difference.
    pub hold: f64,
    /// Seconds a defender stays right on one opponent before it lets go and sets up again.
    pub stay: f64,
    /// One-sigma error of a defender about a protected line in metres, and twice that in seconds about a pin count.
    pub slip: f64,
    /// Chance that a robot in the low part of a flight gets a piece of the note. About 0.3 of flights are low over a
    /// robot standing somewhere in the lane, so 0.1 touches 3% of those passes.
    pub block: f64,
}
impl Pressure {
    pub const OFF: Pressure = Pressure { on: false, react: 0., hold: 1., stay: 0., slip: 0., block: 0. };
    pub const LOW: Pressure = Pressure { on: true, react: 0.15, hold: 1., stay: 2., slip: 0.2, block: 0. };
    pub const CENTRE: Pressure = Pressure { on: true, react: 0.2, hold: 2., stay: 8., slip: 0.2, block: 0.1 };
    pub const HIGH: Pressure = Pressure { on: true, react: 0.25, hold: 4., stay: 20., slip: 0.2, block: 0.33 };
    /// `TRIAL_PRESSURE` is 0, 1 or centre, low, high. `TRIAL_PRESSURE_HOLD` and so on replace single values.
    pub fn read() -> Self {
        let get = |k: &str| std::env::var(k).ok();
        let mut p = match get("TRIAL_PRESSURE").as_deref() {
            None | Some("" | "0") => {
                // A part of the model without its main switch would do nothing unnoticed.
                assert!(["REACT", "HOLD", "STAY", "SLIP", "BLOCK"].iter().all(|k| get(&format!("TRIAL_PRESSURE_{k}")).is_none()), "TRIAL_PRESSURE_* needs TRIAL_PRESSURE");
                return Self::OFF
            }
            Some("1" | "centre") => Self::CENTRE,
            Some("low") => Self::LOW,
            Some("high") => Self::HIGH,
            Some(x) => panic!("TRIAL_PRESSURE is 0, 1, low, centre or high, not {x}"),
        };
        for (k, v) in [("REACT", &mut p.react), ("HOLD", &mut p.hold), ("STAY", &mut p.stay), ("SLIP", &mut p.slip), ("BLOCK", &mut p.block)] {
            if let Some(x) = get(&format!("TRIAL_PRESSURE_{k}")) { *v = x.parse().expect("number") }
        }
        assert!(p.react >= 0. && p.hold >= 1. && p.stay > 0. && p.slip >= 0. && (0. ..=1.).contains(&p.block));
        p
    }
    pub fn off(&self) -> bool {
        !self.on
    }
}
impl Default for Pressure {
    fn default() -> Self { Self::OFF }
}
/// Causes of lost time: a defending opponent, another opponent, a partner, nobody near.
pub const CAUSE: [&str; 4] = ["defender", "opposing traffic", "partner", "nobody near"];
/// Indexed by the alliance that suffers it, or whose pass it is.
#[derive(Clone, Default)]
pub struct Tally {
    pub delay: [[f64; 4]; 2],
    /// The part of the delay by opposing traffic that fell between the two wings.
    pub midfield: [f64; 2],
    pub trips: [u32; 2],
    /// Seconds of contact of moving or working robots with a defender and with other opponents.
    pub contact: [[f64; 2]; 2],
    pub encounters: [[u32; 2]; 2],
    pub worst_trip: f64,
    pub defending: [f64; 2],
    pub passes: [u32; 2],
    /// Passes touched by an opponent and by a partner.
    pub touched: [[u32; 2]; 2],
    /// Times a defender of this alliance let go of a pin.
    pub releases: [u32; 2],
}
#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub p: V,
    pub vel: V,
    pub note: bool,
}
#[derive(Clone, Copy, Default)]
struct Guard {
    /// Job this belongs to, and the errors drawn for it.
    since: f64,
    line: f64,
    count: f64,
    /// Opponent let go, where it was, and when.
    free: Option<(usize, V, f64)>,
    /// Opponent leaned on and for how long.
    lean: (usize, f64),
}
/// The same robot on the same trip with nobody else on the field.
#[derive(Clone)]
struct Trip {
    key: (usize, usize, f64),
    b: Body,
    route: Route,
    home: Option<f64>,
    lag: f64,
    total: f64,
}
#[derive(Clone, Copy)]
struct Flight {
    from: V,
    to: V,
    start: f64,
    air: f64,
    asked: u8,
}
#[derive(Clone)]
pub struct State {
    past: Vec<[Seen; 6]>,
    guard: [Guard; 6],
    mind: [Random; 6],
    trip: [Option<Trip>; 6],
    met: [[f64; 6]; 6],
    flights: Vec<(usize, Flight)>,
    pub tally: Tally,
}
impl State {
    pub fn new(seed: impl Fn(u32) -> Random) -> Self {
        State {
            past: vec![], guard: [Guard::default(); 6], mind: std::array::from_fn(|i| seed(41 + i as u32)),
            trip: std::array::from_fn(|_| None), met: [[-9.; 6]; 6], flights: vec![], tally: Tally::default(),
        }
    }
}
/// Distance of a robot centre from the nearest place where contact is a foul, in the frame of the protected alliance.
fn to_zone(p: V) -> f64 {
    let source = if p.x > 13.5 { (p - v(14.70, 0.)).dot(v(-0.4957, 0.8685)) - 0.48 - R } else { 9. };
    let amp = (p.x - R - 3.30).max(W - 0.45 - R - p.y);
    source.min(amp).min(p.dist(v(3.17, 4.105)) - R - 0.17)
}
/// Seconds to cover `d` and stop there, starting at speed `u` along the way.
fn rest(d: f64, u: f64, top: f64, accel: f64) -> f64 {
    let u = u.clamp(0., top);
    let peak = (u * u / 2. + accel * d).sqrt().max(u).min(top);
    (2. * peak - u) / accel + (d - (2. * peak * peak - u * u) / (2. * accel)).max(0.) / peak
}
/// Height of a pass `t` seconds after it left. The arrival time is the one the match has always used, distance / 9 m/s and
/// 0.4 s. Read as air time it gives a lob: launched at 0.5 m, a 7 m pass takes 1.2 s and tops out at 2 m.
pub fn height(t: f64, air: f64) -> f64 {
    LAUNCH + (G * air / 2. - LAUNCH / air) * t - G * t * t / 2.
}
impl World<'_> {
    pub fn watch(&mut self) {
        let now = std::array::from_fn(|i| { let b = &self.bots[i]; Seen { p: b.b.p, vel: b.b.vel, note: b.note.is_some() } });
        let keep = self.late().max(PACED) + 1;
        let past = &mut self.press.past;
        past.push(now);
        if past.len() > keep { past.remove(0); }
    }
    /// Steps between an event and a driver's knowledge of it.
    fn late(&self) -> usize {
        (self.pressure.react / DT).round() as usize
    }
    /// Ground speed of robot `i` over the last quarter second. A robot pushing against a wall or another robot has a
    /// wheel speed but goes nowhere.
    pub fn pace(&self, i: usize) -> f64 {
        let past = &self.press.past;
        if self.pressure.off() || past.len() <= PACED { return self.bots[i].b.vel.len() }
        past[past.len() - 1][i].p.dist(past[past.len() - 1 - PACED][i].p) / (PACED as f64 * DT)
    }
    /// Opponent `j` as a driver knows it now.
    pub fn view(&self, j: usize) -> Seen {
        let past = &self.press.past;
        if past.is_empty() {
            let b = &self.bots[j];
            return Seen { p: b.b.p, vel: b.b.vel, note: b.note.is_some() }
        }
        let late = self.late().min(past.len() - 1);
        let mut s = past[past.len() - 1 - late][j];
        s.p = maps()[0].field.clamp(s.p + s.vel * (late as f64 * DT), R);
        s
    }
    /// Has defender `i` just let go of `j`?
    pub fn released(&self, i: usize, j: usize) -> bool {
        self.press.guard[i].free.is_some_and(|f| f.0 == j)
    }
    /// Where defender `i` should be to stop opponent `j`, and whether that means going into it.
    /// `plain`: no idea where the opponent is going, only where it is and how it moves.
    pub fn intercept(&self, i: usize, j: usize, plain: bool) -> (V, bool) {
        let (me, s) = (&self.bots[i], self.view(j));
        let side = self.bots[j].side;
        let wait = if plain { me.b.p } else { own(side, EXIT) };
        let slack = ROOM + self.press.guard[i].line;
        let barred = |p: V| to_zone(own(side, p)) < slack;
        if self.released(i, j) || barred(s.p) {
            // Leave it alone, and get out of its way if close: to the side when it comes this way.
            let mut away = me.b.p - s.p;
            let to = own(side, if s.note { SCORE } else { LOAD });
            let way = (if s.vel.len() > 0.5 { s.vel } else { to - s.p }).unit();
            if away.len() < 2.2 && away.dot(way) > 0. {
                let aside = way.perp();
                let mid = v(L / 2., W / 2.) - s.p;
                let hand = if away.dot(aside).abs() > 0.3 { away.dot(aside) } else { mid.dot(aside) };
                away = aside * hand.signum() * away.len()
            }
            return (if away.len() < 2.2 { s.p + away.unit() * 2.4 } else { wait }, false);
        }
        if plain {
            let ahead = (me.b.p.dist(s.p) / me.rated.speed).min(1.);
            return (s.p + s.vel * ahead, true)
        }
        let mut route = Route::default();
        // With a note it is going to the speaker or the amp: whichever it is heading for.
        let goal = if !s.note { own(side, LOAD) } else {
            let way = |g: V| s.vel.dot((own(side, g) - s.p).unit());
            own(side, if way(AMP) > way(SCORE) + 0.1 { AMP } else { SCORE })
        };
        maps()[self.bots[j].s.tall as usize].graph.route(s.p, goal, &mut route);
        // First place on its way where this robot can be before it.
        let (mut at, mut gone, mut k) = (s.p, 0., 0);
        while k < route.len && gone < 9. {
            let left = route.points[k] - at;
            if left.len() <= 0.3 {
                gone += left.len();
                at = route.points[k];
                k += 1
            } else {
                at = at + left.unit() * 0.3;
                gone += 0.3
            }
            if barred(at) { break }
            // Half a metre ahead of the centre is bumper to bumper: that is a push.
            if gone >= 0.5 && me.b.p.dist(at) / me.rated.speed <= gone / PACE { return (at, true) }
        }
        // Beaten. Lean on it from the side if it is right here, else go back to the lane.
        if me.b.p.dist(s.p) < LEAN { (s.p + s.vel * 0.3, true) } else { (wait, false) }
    }
    /// Orders for a defending robot: where to drive, and whether to hit.
    pub fn defend(&mut self, i: usize, job: &Job) -> (V, bool) {
        let t = self.t();
        let j = (1 - self.bots[i].side) * 3 + job.target;
        if self.press.guard[i].since != job.since {
            let Guard { free, lean, .. } = self.press.guard[i];
            let r = &mut self.press.mind[i];
            let mut g = || (r.draw() + r.draw() + r.draw() - 1.5) * 2.;
            let (a, b) = (g(), g());
            let slip = self.pressure.slip;
            self.press.guard[i] = Guard { since: job.since, line: a * slip, count: COUNT + 2. * b * slip, free, lean };
        }
        if let Some((k, at, since)) = self.press.guard[i].free
            && (self.view(k).p.dist(at) > 1.9 || t - since > 5.5) { self.press.guard[i].free = None }
        // The referee's count is held, not wiped, when the two part for a moment.
        for k in (1 - self.bots[i].side) * 3..(1 - self.bots[i].side) * 3 + 3 {
            let g = &mut self.press.guard[i];
            if self.bots[i].b.p.dist(self.bots[k].b.p) < ON {
                if g.lean.0 != k { g.lean = (k, 0.) }
                g.lean.1 += 2. * DT
            } else if g.lean.0 == k { g.lean.1 = (g.lean.1 - DT).max(0.) }
            let pinned = self.pin[i][k].0 > g.count && self.pin[i][k].1 == 0.;
            if (pinned || g.lean == (k, g.lean.1) && g.lean.1 > self.pressure.stay) && !self.released(i, k) {
                self.press.guard[i].lean.1 = 0.;
                self.press.guard[i].free = Some((k, self.view(k).p, t));
                self.press.tally.releases[self.bots[i].side] += 1
            }
        }
        self.intercept(i, j, job.aux.y == 1.)
    }
    /// Two opponents meet. Like `Field::resolve`, but one that stands its ground gives way less.
    pub fn shove(&mut self, i: usize, j: usize, field: &Field) -> bool {
        let hold = self.pressure.hold;
        let (l, r) = self.bots.split_at_mut(j);
        let (a, b) = (&mut l[i].b, &mut r[0].b);
        let d = b.p - a.p;
        if d.sq() >= (a.r + b.r).powi(2) || a.docked && b.docked { return false }
        if a.docked || b.docked { return field.resolve(a, b, 0.3).is_some() }
        let n = d.unit();
        // Standing, or only closing the door: no wish to move along the push.
        let firm = |x: &Body, n: V| if x.want.dot(n).abs() < 0.25 * x.speed { hold } else { 1. };
        let (fa, fb) = (firm(a, n), firm(b, n));
        let share = fb / (fa + fb);
        let over = a.r + b.r - d.len();
        a.p = a.p - n * (over * share);
        b.p = b.p + n * (over * (1. - share));
        let closing = (a.vel - b.vel).dot(n).max(0.);
        a.vel = a.vel - n * (closing * share);
        b.vel = b.vel + n * (closing * (1. - share));
        let slide = (a.vel - b.vel).dot(n.perp()) * 0.3;
        a.vel = a.vel - n.perp() * (slide * share);
        b.vel = b.vel + n.perp() * (slide * (1. - share));
        field.contain(a);
        field.contain(b);
        true
    }
    /// A pass has left robot `i`.
    pub fn launched(&mut self, note: usize, from: V, to: V, air: f64) {
        let (side, start) = (self.passer[note].unwrap() / 3, self.t());
        self.press.tally.passes[side] += 1;
        self.press.flights.push((note, Flight { from, to, start, air, asked: 0 }))
    }
    /// Robots in the low part of a flight. Each gets one chance per pass.
    pub fn lanes(&mut self) {
        let t = self.t();
        let mut all = std::mem::take(&mut self.press.flights);
        all.retain_mut(|(n, f)| {
            let Note::Pass { aim, .. } = self.notes[*n] else { return false };
            let by = self.passer[*n].unwrap();
            let (a, b) = (t - f.start, (t - f.start + DT).min(f.air));
            if a >= f.air { return false }
            let place = |t: f64| f.from + (f.to - f.from) * (t / f.air);
            let low = height(a, f.air).min(height(b, f.air));
            for i in (0..6).map(|k| (by + k) % 6).skip(1) {
                let o = &self.bots[i];
                let tall = if o.s.tall && !physics().level { TALL } else { LOW };
                let hit = low < tall && line_hits(place(a), place(b), o.b.p, R + RING);
                // A partner waiting at the landing lets the note come down.
                if !hit || f.asked >> i & 1 == 1 || i / 3 == by / 3 && o.b.p.dist(aim) < 1.5 { continue }
                f.asked |= 1 << i;
                let r = &mut self.press.mind[i];
                if r.draw() >= self.pressure.block { continue }
                // It drops beside the robot with a little of its way left.
                let (u, w) = (r.draw(), r.draw());
                let way = (f.to - f.from).unit();
                let to = maps()[0].field.clamp(place(a) + way * (u - 0.4) + way.perp() * (1.6 * w - 0.8), 0.2);
                self.press.tally.touched[by / 3][(i / 3 == by / 3) as usize] += 1;
                self.notes[*n] = Note::Pass { t: t + SETTLE, to, aim };
                return false;
            }
            true
        });
        self.press.flights = all
    }
    fn near(&self, i: usize, reach: f64) -> usize {
        let b = &self.bots[i];
        let (mut foe, mut mate, mut def) = (reach, 1.5f64.min(reach), reach);
        for (j, o) in self.bots.iter().enumerate() {
            let d = o.b.p.dist(b.b.p);
            if o.side == b.side { if j != i { mate = mate.min(d) } }
            else if o.job.is_some_and(|k| matches!(k.act, DEFEND | BLOCK)) { def = def.min(d) } else { foe = foe.min(d) }
        }
        if def < reach && def <= foe { 0 } else if foe < reach { 1 } else if mate < 1.5 { 2 } else { 3 }
    }
    /// Lost time, contact and encounters. Looks only, changes nothing in play.
    pub fn measure(&mut self) {
        let t = self.t();
        for i in 0..6 {
            let b = &self.bots[i];
            let (side, body, accel, map) = (b.side, b.b, b.s.accel, &maps()[b.s.tall as usize]);
            let defending = b.job.is_some_and(|j| matches!(j.act, DEFEND | BLOCK));
            if defending { self.press.tally.defending[side] += DT }
            let trip = b.job.filter(|j| !(defending || matches!(j.act, WAIT | MEET | START) || j.act == FAR_ && j.target == FAR.len())
                && b.stage.is_none() && b.down <= 0. && !self.auto());
            let Some(j) = trip else { self.press.trip[i] = None; continue };
            let working = j.working;
            let touched = b.touched;
            for k in (1 - side) * 3..(1 - side) * 3 + 3 {
                let d = self.bots[k].b.p.dist(body.p);
                let who = !self.bots[k].job.is_some_and(|j| matches!(j.act, DEFEND | BLOCK)) as usize;
                if d < 2. * R + 0.03 { self.press.tally.contact[side][who] += DT }
                if d < 1.5 {
                    if t - self.press.met[i][k] > 2. { self.press.tally.encounters[side][who] += 1 }
                    self.press.met[i][k] = t
                }
            }
            if working {
                // Handling stands still while an opponent leans on the robot.
                if touched { let c = self.near(i, CLOSE); self.press.tally.delay[side][c] += DT }
                // Arrived: what counts is when the free drive did.
                if let Some(x) = self.press.trip[i].take() && x.key == (j.act, j.target, j.since) {
                    let c = self.near(i, CLOSE);
                    self.press.tally.delay[side][c] += x.home.map_or(0., |h| t - h) - x.lag
                }
                continue;
            }
            let key = (j.act, j.target, j.since);
            if self.press.trip[i].as_ref().is_none_or(|x| x.key != key) {
                let mut route = Route::default();
                map.graph.route(body.p, j.p, &mut route);
                self.press.trip[i] = Some(Trip { key, b: body, route, home: None, lag: 0., total: 0. });
                self.press.tally.trips[side] += 1;
                continue;
            }
            let cause = self.near(i, CLOSE);
            let top = self.bots[i].s.speed;
            let mut x = self.press.trip[i].take().unwrap();
            let law = |route: &mut Route, p: V| {
                let next = route.point(&map.graph, p);
                let d = p.dist(next) + route.remaining();
                let stop = if j.act == PICK { d + 0.25 } else { d };
                (next, d, top.min((1.5 * accel * stop).sqrt()).min(d * 6.))
            };
            if x.home.is_none() {
                // Orders every other tick, as in the match.
                if self.tick % 2 == 0 {
                    let (next, _, speed) = law(&mut x.route, x.b.p);
                    x.b.want = (next - x.b.p).unit() * speed;
                }
                x.b.advance(DT, false);
                map.field.contain(&mut x.b);
                let d = x.b.p.dist(j.p);
                // The same test of arrival as in the match.
                let there = if j.act == PICK { x.b.p.dist(j.aux) < R + 0.17 } else { d < 0.18 && x.b.vel.len() < 0.5 };
                if there { x.home = Some(t) }
            }
            let left = |p: V, vel: V, route: &mut Route| {
                let (next, d, _) = law(route, p);
                rest(d, vel.dot((next - p).unit()), top, accel)
            };
            let mut route = Route::default();
            map.graph.route(body.p, j.p, &mut route);
            let mine = left(body.p, body.vel, &mut route);
            let alone = x.home.map_or_else(|| left(x.b.p, x.b.vel, &mut x.route), |h| h - t);
            let lag = mine - alone;
            self.press.tally.delay[side][cause] += lag - x.lag;
            if cause == 1 && midfield(body.p) { self.press.tally.midfield[side] += lag - x.lag }
            x.total += lag - x.lag;
            x.lag = lag;
            self.press.tally.worst_trip = self.press.tally.worst_trip.max(x.total);
            self.press.trip[i] = Some(x)
        }
    }
}
/// The calibration table: handwritten `cycle` against `cycle`, and against `cycle` with one dedicated defender, each
/// fixture in both colours. Everything is per alliance per match. Intervals are 95%, over fixtures.
pub fn calibrate(seed: u32, n: u32) -> serde_json::Value {
    use crate::{control::*, play::*};
    use rayon::prelude::*;
    use serde_json::json;
    assert!(physics().pressure.on, "set TRIAL_PRESSURE=1");
    let notes = |w: &World, s: usize| { let p = w.stats.points[s]; p[3] + p[4] / 2. + p[5] / 5. };
    let (a, b) = (Control::Manual(Style::Cycle), Control::Manual(Style::Dedicated));
    type Row = Vec<f64>;
    let rows: Vec<(Row, Vec<f64>)> = (0..n).into_par_iter().map(|k| {
        let free = game(&a, &a, seed + k, false);
        let mut out = vec![0.; 40];
        let mut trips = vec![];
        for s in 0..2 {
            // `s` is the colour of the defended alliance.
            let w = if s == 0 { game(&a, &b, seed + k, false) } else { game(&b, &a, seed + k, false) };
            let (x, y) = (&free.press.tally, &w.press.tally);
            let total = |t: &Tally| t.delay[s].iter().sum::<f64>();
            let fouls = |w: &World, kind: usize| w.stats.fouls[1 - s][kind] as f64;
            let v = [
                notes(&free, s), notes(&w, s), free.score()[s] - w.score()[s], y.delay[s][0], w.stats.points[s][11],
                x.delay[s][1], x.delay[s][0], y.delay[s][1], x.delay[s][2], y.delay[s][2], x.delay[s][3], y.delay[s][3], total(x), total(y),
                x.trips[s] as f64, y.trips[s] as f64, x.contact[s][1], y.contact[s][0], y.contact[s][1],
                x.encounters[s][1] as f64, y.encounters[s][0] as f64, y.encounters[s][1] as f64,
                fouls(&w, 1), fouls(&w, 2), fouls(&w, 3), fouls(&w, 4), fouls(&w, 5), fouls(&w, 0), free.stats.points[s][11],
                y.defending[1 - s], y.releases[1 - s] as f64, w.score()[1 - s], free.score()[s], w.score()[s], notes(&w, 1 - s),
                (free.score()[s] - free.stats.points[s][11]) - (w.score()[s] - w.stats.points[s][11]),
                free.stats.idle[s], w.stats.idle[s], x.midfield[s],
            ];
            for (o, v) in out.iter_mut().zip(v) { *o += v / 2. }
            trips.push(w.stats.longest);
            trips.push(y.worst_trip)
        }
        out.extend([free.stats.longest, free.press.tally.worst_trip]);
        (out, trips)
    }).collect();
    let col = |k: usize| rows.iter().map(|r| r.0[k]).collect::<Vec<_>>();
    let show = |m: Vec<f64>| { let (a, b) = interval(&m); json!([(a * 100.).round() / 100., (b * 100.).round() / 100.]) };
    let one = |k: usize| show(col(k));
    // Ratio of means, with the interval of a ratio estimate.
    let (x, y) = (col(0), col(1));
    let (mx, my) = (interval(&x).0, interval(&y).0);
    let lost = show(x.iter().zip(&y).map(|(x, y)| 100. * (1. - my / mx - (y - my / mx * x) / mx)).collect());
    let top = |f: &dyn Fn(&(Row, Vec<f64>)) -> f64| rows.iter().map(f).fold(0., f64::max);
    json!({
        "physics": physics(), "fixtures": n, "first_seed": seed,
        "targets": {
            "teleop notes, no defender": one(0), "teleop notes, defended": one(1), "notes lost %": lost,
            "points lost": one(2), "points lost without fouls": one(35), "delay by the defender s": one(3), "delay by the defender, % of the alliance's robot time": show(col(3).iter().map(|x| x / 4.05).collect()),
            "foul points given away": one(4), "delay by opposing traffic in midfield, no defender s": one(38),
        },
        "no defender": {"score": one(32), "delay opposing traffic s": one(5), "delay partner s": one(8), "delay nobody near s": one(10), "delay total s": one(12),
            "trips": one(14), "contact s": one(16), "encounters": one(19), "foul points": one(28), "stopped s": one(36),
            "longest stop s": top(&|r| r.0[40]), "most time lost on one trip s": top(&|r| r.0[41])},
        "defended": {"score": one(33), "delay opposing traffic s": one(7), "delay partner s": one(9), "delay nobody near s": one(11),
            "delay total s": one(13), "trips": one(15), "contact defender s": one(17), "contact others s": one(18),
            "encounters defender": one(20), "encounters others": one(21), "stopped s": one(37),
            "longest stop s": top(&|r| r.1[0].max(r.1[2])), "most time lost on one trip s": top(&|r| r.1[1].max(r.1[3]))},
        "defender": {"score": one(31), "teleop notes": one(34), "defending s": one(29), "releases": one(30),
            "fouls": {"source/amp": one(22), "podium": one(23), "stage": one(24), "pin": one(25), "closed source": one(26), "auto line": one(27)}},
    })
}
