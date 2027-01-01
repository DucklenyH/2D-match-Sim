//! Inputs and starting habits of the evolved drive coach. One policy serves all three robots and the human
//! player of an alliance. Each choice is made on its own, from the candidates the world already offers.
//! `joint.rs` holds the coach that decides for the alliance together. It reuses these inputs.
//! Hidden facts stay out: a robot's form in this match is replaced by its rated figures, and nothing about
//! an opponent is used beyond position, velocity, height, a held note and the public score display.
use crate::{Spec, field::*, world::*};
use sim_core::{discovery::Policy, *};

/// The world's 22 inputs, then two habit inputs, robot facts and team facts.
pub const WIDTH: usize = FEATURES + 22;
/// The option is the robot's present job.
pub const KEEPS: usize = FEATURES;
/// The option clashes with a teammate's present job, from 0 to 1.
pub const CROWDS: usize = FEATURES + 1;
/// Two arrivals this far apart in seconds no longer clash.
pub(crate) const APART: f64 = 3.;

/// Starting weights of an untrained coach. Training may strengthen, weaken or reverse them.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Habits {
    /// Value of carrying on with the present job.
    pub hold: f64,
    /// Cost of sending two robots to one place at one time.
    pub space: f64,
}
pub fn founder(h: Habits) -> Policy {
    let width = 3 * WIDTH + 5;
    let mut weights = vec![0.; ACTIONS * width];
    // Every robot job alike. The human player's choices have no habit.
    for act in START..=PARK {
        weights[act * width + 1 + KEEPS] = h.hold;
        weights[act * width + 1 + CROWDS] = -h.space
    }
    serde_json::from_value(serde_json::json!({"actions": ACTIONS, "features": WIDTH, "weights": weights})).unwrap()
}

pub(crate) fn bit(b: bool) -> f64 {
    b as u8 as f64
}
/// Travel time at the rated speed, as `World::travel` does with the true one.
fn travel(s: &Spec, a: V, b: V) -> f64 {
    ride(s.speed, s.accel, a, b)
}
pub(crate) fn handling(act: usize, s: &Spec) -> f64 {
    match act {
        PICK => s.floor.0,
        SOURCE => s.source,
        NEAR_ | FAR_ => s.aim,
        PASS => s.aim + physics().throw,
        AMP_ => s.amp.0,
        CLIMB => s.climb.0,
        TRAP => s.climb.0 + 3.,
        _ => 0.,
    }
}
pub(crate) fn trip(b: &Bot, act: usize, p: V) -> f64 {
    travel(&b.rated, b.b.p, p) + if b.stage.is_some() && act != CLIMB { DOWN } else { 0. }
}
/// How much two jobs get in each other's way. One note serves one robot. Otherwise only robots due at
/// overlapping places at about the same time clash, so a later arrival is free.
fn clash(c: &Cand, due: f64, j: &Job, j_due: f64) -> f64 {
    if c.act == PICK && j.act == PICK && c.target == j.target {
        return 1.;
    }
    if c.p.dist(j.p) < 2. * R { (1. - (due - j_due).abs() / APART).max(0.) } else { 0. }
}

/// What the inputs of all options of one robot have in common.
pub struct Scene<'a> {
    w: &'a World<'a>,
    pub me: &'a Bot,
    pub side: usize,
    /// Inputs that no option changes. The rest is zero.
    x: [f64; WIDTH],
    /// The partners' present jobs and when they are due.
    jobs: [Option<(&'a Job, f64)>; 2],
}
impl<'a> Scene<'a> {
    pub fn new(w: &'a World, by: usize) -> Self {
        let me = &w.bots[by];
        let (side, s) = (me.side, &me.rated);
        let foe = 1 - side;
        let team = &w.bots[side * 3..side * 3 + 3];
        let mut jobs = [None; 2];
        for (slot, (_, b)) in jobs.iter_mut().zip(team.iter().enumerate().filter(|(k, _)| side * 3 + k != by)) {
            *slot = b.job.as_ref().map(|j| {
                let left = if j.working || j.act == WAIT { 0. } else { handling(j.act, &b.rated) };
                (j, trip(b, j.act, j.p) + left)
            })
        }
        let mut x = [0.; WIDTH];
        let turn = if side == 0 { 1. } else { -1. };
        x[24..36].copy_from_slice(&[
            (s.accel - 5.1) / 0.9,
            (s.near - 0.92) * 25.,
            (s.aim - 0.575) * 4.4,
            (s.floor.0 - 0.275) * 8.,
            (s.source - 1.) * 3.3,
            (s.climb.0 - 4.6) / 1.4,
            (s.climb.1 - 0.875) * 13.,
            s.trap / 0.75,
            bit(s.tall),
            own(side, me.b.p).y / (W / 2.) - 1.,
            turn * me.b.vel.x / 4.5,
            me.b.vel.y / 4.5,
        ]);
        x[36] = bit(me.stage.is_some());
        let left = |a: usize| if w.amplified(a, w.t()) { (w.amp_end[a] - w.t()) / 10. } else { 0. };
        x[37..].copy_from_slice(&[
            team.iter().filter(|b| b.stage.is_some()).count() as f64 / 3.,
            w.supply[side] as f64 / 22.5 - 1.,
            w.bank[foe] as f64 - 1.,
            left(side),
            left(foe),
            if w.auto() { (AUTO - w.tick) as f64 / AUTO as f64 } else { 0. },
            team.iter().filter(|b| b.note.is_some() && own(side, b.b.p).x < WING).count() as f64 / 1.5 - 1.,
        ]);
        Scene { w, me, side, x, jobs }
    }
    /// `go` is the option's `trip`.
    pub fn inputs(&self, c: &Cand, go: f64) -> [f64; WIDTH] {
        let (w, me, side, s) = (self.w, self.me, self.side, &self.me.rated);
        let mut x = self.x;
        x[..FEATURES].copy_from_slice(&c.x);
        // Rebuild the three inputs that carry the hidden form.
        let arrive = w.t() + go;
        x[0] = go / 2.5 - 1.;
        x[9] = if w.amplified(side, arrive) { (w.amp_end[side] - arrive) / 5. - 1. } else { -1. };
        x[18] = (s.speed - 4.15) / 0.55;
        if c.act <= PARK || c.act == MEET {
            x[KEEPS] = bit(me.job.is_some_and(|j| (j.act, j.target) == (c.act, c.target)));
            // Being on the chain already leaves nothing to do.
            let due = go + if me.stage.is_some() && c.act == CLIMB { 0. } else { handling(c.act, s) };
            for &(j, j_due) in self.jobs.iter().flatten() {
                x[CROWDS] = f64::max(x[CROWDS], clash(c, due, j, j_due))
            }
        } else {
            // The human player has no body.
            x[24..37].fill(0.)
        }
        x.map(|x| x.clamp(-1., 1.))
    }
}
/// Robot `i` decides. For the human player's choices `c.by` is the robot whose facts stand in.
pub fn inputs(w: &World, i: usize, c: &Cand) -> [f64; WIDTH] {
    debug_assert!(i == c.by || c.act > PARK && c.act != MEET);
    let s = Scene::new(w, c.by);
    s.inputs(c, trip(s.me, c.act, c.p))
}
