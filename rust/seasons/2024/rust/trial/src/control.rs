use crate::{coach, field::*, joint, world::*};
use sim_core::discovery::Policy;

/// Hand-written comparison styles. They use the same candidates and physics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Cycle,
    Relay,
    Guard,
    /// `Cycle` with one robot that defends from AUTO to the last 22 seconds. Meant for `TRIAL_PRESSURE=1`.
    Dedicated,
}
pub enum Control {
    /// Learned utilities. Set bits remove an action type or an observation (tests only).
    Learned { policy: Policy, no_action: u32, no_input: u32 },
    Manual(Style),
    /// Evolved drive coach: public facts, own starting habits, no added bonus.
    Coach(Policy),
    /// Drive coach that values whole assignments: own rows, then rows for pairs of jobs (`joint.rs`).
    Joint(Policy),
    /// A joint coach whose robots are sent to the chain by a plan (`climb.rs`, analysis only).
    Climber(Policy, crate::climb::Plan),
    /// A joint coach that looks at another number of options per robot than `joint::LIMIT` (analysis only).
    Listed(Policy, usize),
    /// A joint coach under hand-made rules (`rules.rs`, analysis only).
    Ruled(Policy, crate::rules::Rules),
    /// A hand-written style with some action types removed (analysis only).
    Cut(Style, u32),
}
impl Control {
    pub fn learned(p: &Policy) -> Self {
        Control::Learned { policy: p.clone(), no_action: 0, no_input: 0 }
    }
    /// The policy of a coach that decides for the whole alliance.
    pub fn joint(&self) -> Option<&Policy> {
        if let Control::Joint(p) | Control::Climber(p, _) | Control::Listed(p, _) | Control::Ruled(p, _) = self { Some(p) } else { None }
    }
    /// Bonus for the present job. The coach has to learn its own.
    pub fn stick(&self) -> f64 {
        if matches!(self, Control::Coach(_)) || self.joint().is_some() { 0. } else { STICK }
    }
    /// Size of the random draw that separates equal options.
    pub fn tie(&self) -> f64 {
        if matches!(self, Control::Coach(_)) || self.joint().is_some() { 1e-9 } else { 0.02 }
    }
    pub fn value(&self, w: &World, i: usize, c: &Cand) -> f64 {
        match self {
            Control::Learned { policy, no_action, no_input } => {
                if no_action >> c.act & 1 == 1 {
                    return -1e6;
                }
                if *no_input == 0 {
                    return policy.score(c.act, &c.x);
                }
                let mut x = c.x;
                for (k, v) in x.iter_mut().enumerate() {
                    if no_input >> k & 1 == 1 {
                        *v = 0.
                    }
                }
                policy.score(c.act, &x)
            }
            Control::Coach(policy) => policy.score(c.act, &coach::inputs(w, i, c)),
            // The world asks for whole assignments instead. This is the job's value without its partners.
            Control::Joint(policy) | Control::Climber(policy, _) | Control::Listed(policy, _) | Control::Ruled(policy, _) => policy.score_lanes(c.act, &joint::single(w, c)),
            Control::Manual(style) => manual(*style, w, i, c),
            Control::Cut(_, mask) if mask >> c.act & 1 == 1 => -1e6,
            Control::Cut(style, _) => manual(*style, w, i, c),
        }
    }
}
/// Points minus the price of time. The price is what a normal cycle earns.
fn manual(style: Style, w: &World, i: usize, c: &Cand) -> f64 {
    const PRICE: f64 = 0.28;
    let me = &w.bots[i];
    let side = me.side;
    let team = side * 3..side * 3 + 3;
    let rem = w.rem();
    let auto = w.auto();
    let cost = PRICE * c.time * if auto { 2. } else { 1. };
    let after = if auto { (AUTO - w.tick) as f64 * DT } else { rem };
    let late = c.time > after;
    // The weakest shooter takes the side job of a style.
    let helper = team.clone().min_by(|&a, &b| {
        let q = |j: usize| w.bots[j].s.range + w.bots[j].s.speed;
        q(a).total_cmp(&q(b))
    });
    // A dedicated defender scores nothing itself, unless it took a note.
    let guard = (style == Style::Dedicated && !auto && rem > 22.).then_some(helper).flatten();
    let helper = helper == Some(i);
    let amp_robot = team.clone().filter(|&j| w.bots[j].s.amp.1 > 0. && guard != Some(j))
        .min_by(|&a, &b| w.bots[a].s.amp.0.total_cmp(&w.bots[b].s.amp.0));
    let guards = guard == Some(i) && me.note.is_none();
    let others = |act: usize, target: usize| team.clone()
        .filter(|&j| j != i && w.bots[j].job.is_some_and(|k| k.act == act && k.target == target)).count() as f64;
    // Partners already heading for this exact spot.
    let near = 4. * (c.x[10] + 1.);
    let end_time = me.s.climb.0 + 5.;
    match c.act {
        START => -(c.target as f64) * if me.s.range > 3.5 { 1. } else { 0.1 },
        NEAR_ | FAR_ => {
            if late { return -50. }
            let pts = if auto { 5. } else if w.amplified(side, w.t() + c.time) { 5. } else { 2. };
            pts * c.prob - cost - near
        }
        AMP_ => {
            if late || w.amplified(side, w.t() + c.time) { return -20. }
            let useful = !auto && w.bank[side] < 2 && rem > 15. + c.time;
            let worth = if auto { 2. } else { 1. } + if useful && amp_robot == Some(i) { 3.5 } else { 0. };
            worth * c.prob - cost - 3. * others(AMP_, 0)
        }
        PASS => {
            let relay = style == Style::Relay && helper && own(side, me.b.p).x > 9. && c.x[21] < 0.6;
            if relay && !late && !auto && c.target == 2 { 3.0 - cost } else { -30. }
        }
        PICK => {
            if late { return -50. }
            // A loose note within about a metre and a half of the defender is taken. Any loose note: who left it there does not matter.
            if guards && c.time < 1.5 { return 12. }
            let foe = if c.x[11] < -0.6 && !auto { 1. } else { 0. };
            2.2 * c.prob - cost - 4. * others(PICK, c.target) - foe
        }
        SOURCE => {
            if late { return -50. }
            // Relay finishers live off the notes thrown forward.
            let wait = style == Style::Relay && !helper && c.x[21] > -0.6 && rem > 20.;
            2.0 - cost - near - if wait { 3. } else { 0. }
        },
        DEFEND if guards => {
            // One it can stop, rather the present one, not the one it just let go.
            let foe = (1 - side) * 3 + c.target;
            6. + 1.5 * c.aux.x - 0.5 * c.time
                + if me.job.is_some_and(|j| (j.act, j.target) == (DEFEND, c.target)) { 1. } else { 0. }
                - if w.released(i, foe) { 4. } else { 0. }
        }
        DEFEND => {
            let on = style == Style::Guard && helper && rem > 22. && w.t() > 18.;
            let v = own(side, w.bots[(1 - side) * 3 + c.target].b.p);
            // Meet carriers in open field, away from the protected places.
            if on && v.x > 6.5 && v.x < 13.5 && v.y < 7. { 2. + c.prob - cost } else { -40. }
        }
        BLOCK => if style == Style::Guard && helper && rem > 22. && c.target == 1 { 0.5 } else { -40. },
        CLIMB | TRAP => {
            if me.stage.is_some() { return 100. }
            if rem > end_time + w.travel(i, c.p) + 2. || rem < c.time + 0.3 { return -40. }
            20. + 3. * c.prob + 2. * (c.x[21] + 1.).min(1.) * c.prob
                - 2.5 * (c.x[21] > 0.5) as u8 as f64 - 3. * others(CLIMB, c.target) - 0.1 * c.time
                + if c.act == TRAP { 5. * me.s.trap } else { 0. }
        }
        WAIT => -1.5 - cost,
        PARK => if rem < c.time + 2.5 { 10. - c.time - near } else { -40. },
        BUTTON => 0.,
        HOLD => {
            let armed = team.clone().filter(|&j| w.bots[j].note.is_some() && own(side, w.bots[j].b.p).x < 9.).count();
            if armed >= 2 || rem < 14. || armed == 1 && c.x[13] > -0.6 { -1. } else { 1. }
        }
        SPOT => c.x[21] + c.prob * 3. ,
        _ => -40.,
    }
}
