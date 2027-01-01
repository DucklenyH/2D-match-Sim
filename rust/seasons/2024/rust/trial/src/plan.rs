//! Which plan an alliance follows, and where its passes land, by what it can see. Used by the rules "h", "L" and "Y" of
//! `rules.rs`. Two plans: feed (the "P" rule) and cycle (the coach on its own, worth 0). Feed is worth one linear score.
//! The state belongs to the match (`World::plan`), so matches can change threads freely.
use crate::{field::*, rules::Rules, world::*};
use sim_core::V;

/// Inputs of the score of feeding: 1, time left, score difference, amp charge or window, opponent near the landing,
/// opponent near a passer, recent share of passes stolen, loose notes in the own wing.
pub const INPUTS: usize = 8;
pub const INPUT: [&str; INPUTS] = ["bias", "time left", "lead", "amp", "foe at landing", "foe at passer", "stolen share", "loose at home"];
/// The switch written by hand: feed unless an opponent stays near the landing or near a passer.
pub const HAND: [f64; INPUTS] = [2., 0., 0., 0., -5., -5., 0., 0.];
/// Seconds between decisions, seconds that a plan is kept at least, and how clearly the other one must be better.
const EVERY: f64 = 3.;
const KEEP: f64 = 6.;
const MARGIN: f64 = 0.25;
/// Seconds over which the two distances are averaged, and after which a stolen pass is mostly forgotten.
const LAST: f64 = 8.;
const FORGET: f64 = 20.;
/// A landing must be this much farther from every opponent to replace the present one, in metres.
const FARTHER: f64 = 1.;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub feed: bool,
    /// The plan each robot is under. One with a note or at work finishes first.
    pub under: [bool; 3],
    /// Place in `LANDINGS`.
    pub spot: usize,
    since: f64,
    next: f64,
    foe: [f64; 2],
    stolen: f64,
    /// Own passes recovered and stolen so far.
    seen: [u32; 2],
    /// For reports: times the plan changed, and seconds of feeding.
    pub switches: u32,
    pub feeding: f64,
}
impl Default for State {
    fn default() -> Self {
        State { feed: true, under: [true; 3], spot: 0, since: -KEEP, next: 0., foe: [0.; 2], stolen: 0., seen: [0; 2], switches: 0, feeding: 0. }
    }
}
/// 1 for an opponent on the spot, 0 from `reach` metres on.
fn close(w: &World, side: usize, p: V, reach: f64) -> f64 {
    (1. - gap(w, side, p) / reach).max(0.)
}
/// Distance of the nearest opponent, as drivers see it.
fn gap(w: &World, side: usize, p: V) -> f64 {
    let foe = (1 - side) * 3;
    (foe..foe + 3).map(|j| w.view(j).p.dist(p)).fold(f64::INFINITY, f64::min)
}
pub fn inputs(w: &World, side: usize) -> [f64; INPUTS] {
    let s = &w.plan[side];
    let (loose, _, lead) = w.seen(side);
    [1., w.rem() / 67.5 - 1., lead, if w.amplified(side, w.t()) { 1. } else { w.bank[side] as f64 / 2. }, s.foe[0], s.foe[1], s.stolen, (loose / 2. - 1.).min(1.)]
}
/// One tick of an alliance under `rules`.
pub fn track(w: &mut World, side: usize, rules: &Rules) {
    if w.auto() || rules.score.is_none() && rules.spots.is_empty() { return }
    let t = w.t();
    let mut s = w.plan[side];
    let place = |k: usize| own(side, LANDINGS[k]);
    if let Some(&first) = rules.spots.first() {
        if !rules.spots.contains(&s.spot) { s.spot = first }
        let best = *rules.spots.iter().max_by(|a, b| gap(w, side, place(**a)).total_cmp(&gap(w, side, place(**b)))).unwrap();
        if gap(w, side, place(best)) > gap(w, side, place(s.spot)) + FARTHER { s.spot = best }
    } else { s.spot = rules.landing() }
    let Some(score) = &rules.score else { w.plan[side] = s; return };
    let (passers, _) = rules.roles(w, side);
    let pressed = (0..3).filter(|&k| passers[k]).map(|k| close(w, side, w.bots[side * 3 + k].b.p, 2.5)).fold(0., f64::max);
    for (x, now) in s.foe.iter_mut().zip([close(w, side, place(s.spot), 4.), pressed]) { *x += (now - *x) * DT / LAST }
    s.stolen *= 1. - DT / FORGET;
    let seen = [w.stats.passes_got[side], w.stats.theft[1 - side]];
    for (k, n) in seen.iter().enumerate() { for _ in s.seen[k]..*n { s.stolen += 0.25 * (k as f64 - s.stolen) } }
    let robbed = seen[1] > s.seen[1];
    s.seen = seen;
    w.plan[side] = s;
    if (t >= s.next || robbed) && t - s.since >= KEEP {
        s.next = t + EVERY;
        let worth: f64 = inputs(w, side).iter().zip(score).map(|(x, w)| x * w).sum();
        if if s.feed { worth < -MARGIN } else { worth > MARGIN } {
            s.feed = !s.feed;
            s.since = t;
            s.switches += 1
        }
    }
    for (k, u) in s.under.iter_mut().enumerate() {
        let b = &w.bots[side * 3 + k];
        if b.note.is_none() && !b.job.is_some_and(|j| j.working) { *u = s.feed }
    }
    if s.feed { s.feeding += DT }
    w.plan[side] = s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ROSTER, control::Control, draft, play::game, rules};
    use sim_core::v;
    fn coach(spec: &str) -> Control {
        rules::side(&format!("rule={spec}={}/../../policies/warm/joint/s41.coach.json", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }
    /// An opponent that stays at the landing ends feeding, but a loaded robot finishes first. Once it is gone, feeding returns.
    #[test]
    fn the_hand_switch_leaves_a_camper_and_comes_back() {
        for side in 0..2 {
            let c = coach("P0/3/20,m,h");
            let Control::Ruled(_, r) = &c else { panic!() };
            let mut w = World::new(draft(611_010).map(|k| &ROSTER[k]), [&c, &c], 611_010, false);
            w.set_clock(AUTO + GAP);
            let (me, foe) = (side * 3, (1 - side) * 3);
            for (i, b) in w.bots.iter_mut().enumerate() { b.job = None; b.note = None; b.b.p = own(i / 3, v(3. + i as f64 % 3., 1.)) }
            w.bots[me].note = Some(0);
            let mut run = |w: &mut World, seconds: f64| for _ in 0..(seconds / DT) as usize { track(w, side, r); w.set_clock(w.tick + 1) };
            run(&mut w, 8.);
            assert!(w.plan[side].feed);
            w.bots[foe].b.p = own(side, LANDINGS[0]);
            run(&mut w, 2.);
            assert!(w.plan[side].feed, "one visit is not enough");
            run(&mut w, 12.);
            assert!(!w.plan[side].feed && w.plan[side].under == [true, false, false]);
            w.bots[me].note = None;
            run(&mut w, DT * 1.5);
            assert_eq!(w.plan[side].under, [false; 3]);
            w.bots[foe].b.p = own(side, v(8., 1.));
            run(&mut w, 30.);
            assert!(w.plan[side].feed && w.plan[side].switches == 2)
        }
    }
    /// Plans change no sooner than allowed, in whole matches, and matches side by side do not touch each other.
    #[test]
    fn plans_are_kept_and_belong_to_the_match() {
        let (a, b) = (coach("P0/3/20,m,h"), coach("T"));
        let new = |s: u32| World::new(draft(s).map(|k| &ROSTER[k]), [&a, &b], s, false);
        let alone = [611_011, 611_012].map(|s| game(&a, &b, s, false).score());
        let mut both = [new(611_011), new(611_012)];
        let mut changed = [-9f64; 2];
        while both[0].tick < TICKS { for (w, last) in both.iter_mut().zip(&mut changed) {
            let old = w.plan[0].feed;
            w.step();
            if w.plan[0].feed != old { assert!(w.t() - *last > KEEP - 1e-9); *last = w.t() }
        } }
        assert!(both.iter().all(|w| w.plan[0].switches > 0));
        assert_eq!(both.map(|mut w| { w.play(); w.score() }), alone)
    }
    /// A switch that always wants to feed is the plan itself, and one that never does is soon the coach itself.
    #[test]
    fn fixed_choices_are_the_fixed_plans() {
        let (foe, plan) = (coach("T"), coach("P0/3/20,m"));
        let play = |c: &Control| game(c, &foe, 611_013, false).score();
        assert_eq!(play(&coach("P0/3/20,m,L9/0/0/0/0/0/0/0")), play(&plan));
        assert_eq!(play(&coach("P0/3/20,m,Y0")), play(&plan));
        assert_eq!(play(&coach("P0/3/20,m,h")), play(&coach("P0/3/20,m,L2/0/0/0/-5/-5/0/0")));
        assert!(game(&coach("P0/3/20,m,L-9/0/0/0/0/0/0/0"), &foe, 611_013, false).plan[0].feeding < 1.)
    }
}
