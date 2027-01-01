//! One policy for the whole alliance. Every robot and the person at the outpost decide on their own, at their own
//! moments, from public facts and their partners' present jobs.
use crate::decide::{Cand, FEATURES as BASE};
use crate::{field::*, world::*};
use sim_core::{Random, V, discovery::Policy};

/// The deciding robot: hardware, place, speed, target, tower, time on the job, clash with a partner's present job.
const ACTOR: usize = 18;
/// Both alliances: stocks, loads, places, towers, the person at the outpost.
const TEAM: usize = 18;
pub const WIDTH: usize = BASE + ACTOR + TEAM;
/// The option is the present job.
pub(crate) const KEEPS: usize = 17;
/// The option clashes with a partner's present job.
pub(crate) const CROWDS: usize = BASE + ACTOR - 1;
/// Two arrivals this far apart in seconds no longer clash.
pub(crate) const APART: f64 = 3.;

/// Starting weights of an untrained coach. Training may strengthen, weaken or reverse them.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Habits {
    /// Value of carrying on with the present job.
    pub hold: f64,
    /// Cost of going where a partner is going at the same time.
    pub space: f64,
}
/// The same start for every robot job. The person at the outpost has no habits.
pub fn founder(h: Habits) -> Policy {
    let width = 3 * WIDTH + 5;
    let mut weights = vec![0.; ACTIONS * width];
    for act in 0..=OUTPOST as usize {
        weights[act * width + 1 + KEEPS] = h.hold;
        weights[act * width + 1 + CROWDS] = -h.space;
    }
    serde_json::from_value(serde_json::json!({"actions": ACTIONS, "features": WIDTH, "weights": weights})).unwrap()
}

pub(crate) fn bit(b: bool) -> f64 {
    b as u8 as f64
}
pub(crate) fn unit(x: f64) -> f64 {
    x.clamp(-1., 1.)
}
/// A place in the alliance's own view.
pub(crate) fn place(side: usize, p: V) -> [f64; 2] {
    let q = rel(side, p);
    [unit(q.x / W * 2. - 1.), unit(q.y / H * 2. - 1.)]
}
/// A robot goes to its target for every job except a pass, whose target is where the fuel lands.
pub(crate) fn goes(action: u8) -> bool {
    action != PASS && action <= OUTPOST
}
/// Hub-active share of a candidate's window without reading the unresolved shift winner during AUTO.
pub(crate) fn safe_window(w: &World, c: &Cand) -> f64 {
    if w.auto() {
        let work = c.work.max(0.5);
        let lit = (0..5).map(|k| w.t + c.travel + work * (k as f64 + 0.5) / 5.);
        lit.map(|t| if t >= SHIFTS { 0.5 } else { bit(!(AUTO_END..TELEOP).contains(&t)) }).sum::<f64>() / 5.
    } else {
        c.win
    }
}

/// What does not depend on the option. Opponents add only what can be seen: places, fill of the hopper, tower.
/// Never their jobs, and no robot's true pace.
struct View {
    side: usize,
    actor: [f64; ACTOR],
    team: [f64; TEAM],
    /// Where partners are going and when they arrive.
    partners: [Option<(V, f64)>; 2],
}
impl View {
    fn new(w: &World, i: usize, human: bool) -> Self {
        let (side, foe) = (i / 3, 1 - i / 3);
        let (b, hw) = (&w.bots[i], w.hw[i]);
        let mut actor = [0.; ACTOR];
        let mut partners = [None; 2];
        if !human {
            let ([x, y], v) = (place(side, b.b.p), rel_dir(side, b.b.vel));
            actor[..16].copy_from_slice(&[
                bit(hw.tall),
                bit(hw.turret),
                (hw.speed - 4.1) * 2.,
                (hw.accel - 5.5) / 1.5,
                (hw.hopper as f64 - 35.) / 15.,
                (hw.intake - 9.) / 3.,
                (hw.hit - 0.8) * 8.,
                hw.climb_ok,
                x,
                y,
                v.x / 5.,
                v.y / 5.,
                bit(b.tower != Tower::Off),
                w.level(i) as f64 / 3.,
                (w.t - b.chosen) / 10.,
                hw.climb_time[2] / 12.,
            ].map(unit));
            // 16 is the target across the field and 17 the clash.
            for (slot, j) in partners.iter_mut().zip((side * 3..side * 3 + 3).filter(|&j| j != i)) {
                let o = &w.bots[j];
                if !o.done && goes(o.choice.action) {
                    let p = w.place(j, o.choice);
                    let due = if p.dist(o.b.p) < 0.3 { 0. } else { route(o.b.p, p, w.hw[j].speed, w.hw[j].tall, &w.busy[side]).0 };
                    *slot = Some((p, due))
                }
            }
        }
        let trio = |s: usize| s * 3..s * 3 + 3;
        let fill = |s: usize| trio(s).map(|j| w.bots[j].load.len() as f64 / w.hw[j].hopper as f64).sum::<f64>() / 3.;
        let mean = |s: usize| place(side, trio(s).fold(V::ZERO, |a, j| a + w.bots[j].b.p) * (1. / 3.));
        let docked = |s: usize| trio(s).filter(|&j| w.bots[j].tower != Tower::Off).count() as f64 / 3.;
        let (mut chute, mut middle) = ([0.; 2], 0.);
        for b in &w.balls {
            match b.st {
                St::Chute(s) => chute[s as usize] += 1.,
                St::Floor if (BACK..W - BACK).contains(&b.p.x) => middle += 1.,
                _ => {}
            }
        }
        let ([ox, oy], [fx, fy]) = (mean(side), mean(foe));
        let hand = w.human[side];
        let team = [
            w.zone_stock[side] as f64 / 200.,
            w.zone_stock[foe] as f64 / 200.,
            middle / 300.,
            if w.active(foe) { 1. } else { -1. },
            (w.score[side] - w.score[foe]) as f64 / 300.,
            fill(side) * 2. - 1.,
            fill(foe) * 2. - 1.,
            chute[side] / 24.,
            chute[foe] / 24.,
            ox,
            oy,
            fx,
            fy,
            docked(side),
            docked(foe),
            bit(hand == THROW),
            bit(hand == DUMP),
            w.left() / 30.,
        ].map(unit);
        Self { side, actor, team, partners }
    }
    /// From 0 to 1. Only robots due at overlapping places at about the same time clash, so a later arrival is free.
    fn clash(&self, action: u8, p: V, due: f64) -> f64 {
        let one = |(q, at): (V, f64)| if q.dist(p) < 2. * R { (1. - (at - due).abs() / APART).max(0.) } else { 0. };
        if goes(action) { self.partners.iter().flatten().map(|&o| one(o)).fold(0., f64::max) } else { 0. }
    }
    fn row(&self, w: &World, i: usize, c: &Cand) -> [f64; WIDTH] {
        let mut x = [0.; WIDTH];
        x[..BASE].copy_from_slice(&c.x);
        x[KEEPS] = bit(c.same);
        if w.auto() {
            // The order of the shifts is unknown until AUTO is settled, and the prepared input assumes one.
            x[13] = safe_window(w, c);
        }
        x[BASE..BASE + ACTOR].copy_from_slice(&self.actor);
        if c.action <= OUTPOST {
            let p = w.place(i, Choice { action: c.action, target: c.target });
            x[CROWDS - 1] = place(self.side, p)[1];
            x[CROWDS] = self.clash(c.action, p, c.travel)
        }
        x[BASE + ACTOR..].copy_from_slice(&self.team);
        x
    }
}

/// Inputs of every option, for one robot or for the person at the outpost.
pub fn inputs(w: &World, i: usize, list: &[Cand]) -> Vec<[f64; WIDTH]> {
    let view = View::new(w, i, list[0].action >= THROW);
    list.iter().map(|c| view.row(w, i, c)).collect()
}

/// The best value wins. Nothing is added to it, also not for the present job. Exact ties are drawn by kind of job,
/// then by target, so a neutral policy does not prefer the job with most targets.
pub fn choose(w: &World, i: usize, list: &[Cand], p: &Policy, rng: &mut Random) -> Choice {
    let kind: [f64; ACTIONS] = std::array::from_fn(|_| rng.draw());
    let mut best = ((f64::NEG_INFINITY, 0., 0.), 0);
    for (n, (c, x)) in list.iter().zip(inputs(w, i, list)).enumerate() {
        let key = (p.score_lanes(c.action as usize, &x), kind[c.action as usize], rng.draw());
        if key > best.0 {
            best = (key, n)
        }
    }
    let c = &list[best.1];
    Choice { action: c.action, target: c.target }
}
