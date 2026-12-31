//! One simultaneous decision for an alliance, from a public snapshot.
//! Learned and manual evaluation read the snapshot and never the world.
use crate::{control::*, field::*, world::*};
use drive_coach::{Task, assign_bounded};
use sim_core::{discovery::Policy, *};

/// Capabilities, position, velocity, target, commitment, progress, AUTO exit, recent block and
/// clash with a teammate's present job, for the deciding actor.
const ACTOR: usize = 25;
/// Team context for single values and pairs.
const CORE: usize = 21;
/// Further team context for single values only.
const FIELD: usize = 7;
/// Relations between two actors and their proposed tasks.
const PAIR: usize = 28;
/// Time left, late, auto, endgame, reserve and lead, copied from the shared base into pair rows.
const CLOCK: [usize; 6] = [4, 5, 6, 7, 11, 18];
/// Single rows: F, ACTOR, CORE, FIELD. Pair rows: partner's action one-hot, PAIR, CORE, CLOCK.
pub const WIDTH: usize = F + ACTOR + CORE + FIELD;
const RELATION: usize = WIDTH - A;
const _: () = assert!(RELATION == PAIR + CORE + CLOCK.len());
/// Single inputs: the option is the actor's present job; the option clashes with a teammate's present job.
const KEEPS: usize = F + 20;
const CROWDS: usize = F + 24;
/// Pair input: the two proposed jobs clash.
const CLASH: usize = A + PAIR - 1;
/// Two arrivals this far apart in seconds no longer clash.
const APART: f64 = 3.;

/// Starting weights of an untrained coach. Training may strengthen, weaken or reverse them.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Habits {
    /// Value of carrying on with the present job.
    pub hold: f64,
    /// Cost of sending two robots to one place at one time.
    pub space: f64,
}
pub fn founder(joint: bool, h: Habits) -> Policy {
    let rows = if joint { 2 * A } else { A };
    let width = 3 * WIDTH + 5;
    let mut weights = vec![0.; rows * width];
    for act in 0..=WAIT {
        weights[act * width + 1 + KEEPS] = h.hold;
        if joint {
            // Both directions of a pair are added, so each carries half.
            weights[(A + act) * width + 1 + CLASH] = -h.space / 2.
        } else {
            weights[act * width + 1 + CROWDS] = -h.space
        }
    }
    serde_json::from_value(serde_json::json!({"actions": rows, "features": WIDTH, "weights": weights})).unwrap()
}

/// Candidates kept per actor by the bounded search.
const LIMIT: usize = 8;

#[derive(Clone, Copy)]
struct Own {
    /// Rated hardware. None for the human player and the button.
    k: Option<Spec>,
    p: V,
    vel: V,
    ball: bool,
    elec: f64,
    work: f64,
    exited: bool,
    /// Last communicated task.
    job: Option<(usize, usize)>,
    /// Task whose approach was blocked within the last 3 s, as the robot reports.
    blocked: Option<(usize, usize)>,
}
/// Opponents contribute positions, velocities and visible basketballs. Their hopper load, jobs, hardware
/// and condition are unknown to the coach, as is the true pace of its own robots.
struct Snapshot {
    side: usize,
    facts: Facts,
    actors: [Own; 5],
    options: [Vec<Candidate>; 5],
    base: [f64; F],
    core: [f64; CORE],
    field: [f64; FIELD],
}
fn bit(b: bool) -> f64 {
    b as u8 as f64
}
fn unit(x: f64) -> f64 {
    x.clamp(-1., 1.)
}
/// A field position in the alliance's own frame.
fn place(side: usize, p: V) -> [f64; 2] {
    let q = w(side, p);
    [unit(q.x / SIZE.x * 2. - 1.), unit(q.y / SIZE.y * 2. - 1.)]
}
fn motion(side: usize, p: V) -> [f64; 2] {
    let s = if side == 0 { 0.2 } else { -0.2 };
    [unit(p.x * s), unit(p.y * s)]
}
fn far(a: V, b: V) -> f64 {
    unit(a.dist(b) / 8. - 1.)
}
fn speed(k: &Spec) -> f64 {
    unit((k.speed - 4.) * 2.)
}
fn capacity(k: &Spec) -> f64 {
    unit((k.cap - 65.) / 25.)
}
fn hardware(k: &Spec) -> [f64; 14] {
    [
        speed(k),
        (k.accel - 5.5) / 1.5,
        (k.pick - 0.55) * 4.,
        (k.dunk[0] - 1.1) * 4.,
        (k.dunk[1] - 1.2) * 3.,
        (k.dunk[2] - 1.7) * 2.,
        (k.hit[0] - 0.93) * 20.,
        (k.hit[1] - 0.92) * 20.,
        (k.hit[2] - 0.88) * 15.,
        capacity(k),
        (k.intake - 17.) / 5.,
        (k.dump - 18.) / 7.,
        k.shot / 12.,
        bit(k.throw),
    ]
    .map(unit)
}
impl Snapshot {
    fn new(g: &World<'_>, side: usize, options: &[Vec<Candidate>; 5]) -> Self {
        let (t, foe) = (g.t, 1 - side);
        let base = base(g, side);
        let stacks = [g.stack(0), g.stack(1)];
        let facts = Facts::new(g, side, stacks);
        let human = &g.human[side];
        let actors = std::array::from_fn(|i| {
            if i < 3 {
                let b = &g.bots[side * 3 + i];
                Own {
                    k: Some(b.k),
                    p: b.b.p,
                    vel: b.b.vel,
                    ball: b.ball.is_some(),
                    elec: b.elec as f64,
                    work: b.work,
                    exited: b.exited,
                    job: Some((b.job.act, b.job.id)),
                    blocked: (b.avoid.2 > t).then_some((b.avoid.0, b.avoid.1)),
                }
            } else {
                Own {
                    k: None,
                    p: w(side, BOX),
                    vel: V::ZERO,
                    ball: false,
                    elec: 0.,
                    work: 0.,
                    exited: false,
                    job: (i == 3 && human.busy).then_some((human.act, 0)),
                    blocked: None,
                }
            }
        });
        // Rebuild the inputs. Those made for legacy brains include a robot's hidden pace.
        let options = std::array::from_fn(|i| {
            options[i]
                .iter()
                .map(|c| {
                    let mut c = Candidate { x: base, ..*c };
                    if c.act == SHADOW {
                        c.qty = bit(g.bots[c.id].ball.is_some())
                    }
                    c.x = if i < 3 { robot_x(g, side * 3 + i, &c, 1.) } else { human_x(g, side, &c) };
                    c
                })
                .collect()
        });
        let (mut held, mut ready, mut floor) = ([0.; 2], 0., 0.);
        for b in &g.balls {
            match b.at {
                At::Human(s, r, _) => {
                    held[s] += 1.;
                    ready += bit(s == side && r <= t)
                }
                At::Floor | At::Flight(_) => floor += 1.,
                _ => {}
            }
        }
        let them = &g.bots[foe * 3..foe * 3 + 3];
        let mean = |f: fn(&Bot) -> V| them.iter().fold(V::ZERO, |a, b| a + f(b)) * (1. / 3.);
        let ([px, py], [vx, vy]) = (place(side, mean(|b| b.b.p)), motion(side, mean(|b| b.b.vel)));
        let fill = |s: usize, k: usize| stacks[s][k] as f64 / CAP[k] as f64;
        let core = [
            fill(side, 0),
            fill(side, 1),
            fill(side, 2),
            fill(foe, 0),
            fill(foe, 1),
            fill(foe, 2),
            g.tank[side] as f64 / 100.,
            g.tank[foe] as f64 / 100.,
            (g.sink % 100) as f64 / 100.,
            g.bonus[side] as f64 / 3.,
            ((g.active[side] - t) / 10.).max(0.),
            ((g.active[foe] - t) / 10.).max(0.),
            (phase_end(t) - t) / 100.,
            human.elec as f64 / 250.,
            held[side] / 12.,
            ready / 12.,
            facts.elec.iter().sum::<usize>() as f64 / 270.,
            facts.ball.iter().filter(|b| **b).count() as f64 / 3.,
            them.iter().filter(|b| b.ball.is_some()).count() as f64 / 3.,
            px,
            py,
        ]
        .map(unit);
        let field = [
            g.human[foe].elec as f64 / 250.,
            held[foe] / 12.,
            vx,
            vy,
            g.reserve(foe) as f64 / 150.,
            floor / 30.,
            g.blocks.iter().sum::<usize>() as f64 / 500.,
        ]
        .map(unit);
        Self { side, facts, actors, options, base, core, field }
    }
    fn committed(&self, i: usize, c: &Candidate) -> bool {
        self.actors[i].job == Some((c.act, c.id))
    }
    fn blocked(&self, i: usize, c: &Candidate) -> bool {
        self.actors[i].blocked == Some((c.act, c.id))
    }
    /// How much two robots' jobs get in each other's way, from 0 to 1. One basketball serves one robot. Otherwise
    /// only robots due at overlapping places at about the same time clash, so a later arrival is free.
    fn clash(&self, c: &Candidate, c_due: f64, d: &Candidate, d_due: f64) -> f64 {
        if c.act == FLOOR_BALL && (c.act, c.id) == (d.act, d.id) {
            return 1.;
        }
        let near = c.p.dist(d.p) < 2. * R;
        // Input 0 is (seconds until done) / 6 - 1.
        if near { (1. - 6. * (c_due - d_due).abs() / APART).max(0.) } else { 0. }
    }
    fn single(&self, i: usize, c: &Candidate) -> Vec<f64> {
        let a = &self.actors[i];
        let mut own = [0.; ACTOR];
        if let Some(k) = &a.k {
            own[..14].copy_from_slice(&hardware(k))
        }
        own[14..16].copy_from_slice(&place(self.side, a.p));
        own[16..18].copy_from_slice(&motion(self.side, a.vel));
        own[18..20].copy_from_slice(&place(self.side, c.p));
        own[20] = bit(self.committed(i, c));
        own[21] = unit(a.work / 2.);
        own[22] = bit(a.exited);
        own[23] = bit(self.blocked(i, c));
        if i < 3 {
            for j in (0..3).filter(|&j| j != i) {
                // A present job that is no longer possible is not listed and cannot clash.
                if let Some(d) = self.options[j].iter().find(|d| self.committed(j, d)) {
                    own[24] = f64::max(own[24], self.clash(c, c.x[0], d, d.x[0]))
                }
            }
        }
        let mut x = Vec::with_capacity(WIDTH);
        x.extend(c.x.map(unit));
        x.extend(own);
        x.extend(self.core);
        x.extend(self.field);
        x
    }
    /// Value inputs for actor i doing its task a while actor j does its task b.
    fn relation(&self, i: usize, a: usize, j: usize, b: usize, out: &mut [f64]) {
        let (me, you) = (&self.actors[i], &self.actors[j]);
        let (c, d) = (&self.options[i][a], &self.options[j][b]);
        let gap = c.p.dist(d.p);
        let k = |o: &Own| o.k.as_ref().map_or([0.; 2], |k| [speed(k), capacity(k)]);
        let ([my_speed, my_cap], [your_speed, your_cap]) = (k(me), k(you));
        let pair: [f64; PAIR] = [
            far(c.p, d.p),
            bit(gap < 2. * R),
            bit((c.act, c.id) == (d.act, d.id)),
            // Input 0 is an arrival time for robots only.
            if me.k.is_some() && you.k.is_some() { (c.x[0] - d.x[0]) / 2. } else { 0. },
            far(you.p, c.p),
            far(me.p, d.p),
            far(me.p, you.p),
            bit(self.committed(i, c)),
            bit(self.committed(j, d)),
            bit(me.ball),
            bit(you.ball),
            unit(me.elec / 90.),
            unit(you.elec / 90.),
            unit(c.x[0]),
            unit(d.x[0]),
            unit(c.x[1]),
            unit(d.x[1]),
            unit(c.x[2]),
            unit(d.x[2]),
            unit(c.x[3]),
            unit(d.x[3]),
            my_speed,
            my_cap,
            your_speed,
            your_cap,
            unit((me.elec + you.elec) / 180.),
            bit(self.blocked(i, c)),
            if i < 3 && j < 3 { self.clash(c, c.x[0], d, d.x[0]) } else { 0. },
        ];
        out[..PAIR].copy_from_slice(&pair);
        out[PAIR..PAIR + CORE].copy_from_slice(&self.core);
        out[PAIR + CORE..].copy_from_slice(&CLOCK.map(|n| unit(self.base[n])));
    }
    /// No bonus or exclusion is added to the policy's values, including for the current task.
    fn learned(&self, p: &Policy, joint: bool, rng: &mut Random) -> [usize; 5] {
        let tasks: [Vec<Task>; 5] = std::array::from_fn(|i| {
            self.options[i].iter().map(|c| Task { kind: c.act, features: self.single(i, c) }).collect()
        });
        let score = |row: usize, x: &[f64]| p.score_lanes(row, x);
        if joint {
            let relation = |i: usize, a: usize, j: usize, b: usize, out: &mut [f64]| self.relation(i, a, j, b, out);
            let best = assign_bounded(&tasks, A, WIDTH, score, relation, |_: &[usize]| true, || rng.draw(), LIMIT)
                .expect("every actor has an option");
            return std::array::from_fn(|i| best.choices[i]);
        }
        // The same shortlist and tie draw, one actor at a time.
        std::array::from_fn(|i| {
            if tasks[i].len() == 1 {
                return 0;
            }
            let none = |_: usize, _: usize, _: usize, _: usize, _: &mut [f64]| {};
            assign_bounded(&tasks[i..i + 1], A, WIDTH, score, none, |_: &[usize]| true, || rng.draw(), LIMIT)
                .expect("every actor has an option")
                .choices[0]
        })
    }
    /// The benchmark's rules with the small draws, the hold on a current task and the penalty on a blocked one of the legacy controller.
    fn manual(&self, tactic: &Tactic, rng: &mut Random) -> [usize; 5] {
        std::array::from_fn(|i| {
            if self.options[i].len() == 1 {
                return 0;
            }
            let kind: [f64; A] = std::array::from_fn(|_| rng.draw() * 1e-3);
            let mut best = (f64::NEG_INFINITY, 0);
            for (n, c) in self.options[i].iter().enumerate() {
                let hold = if i < 3 && self.committed(i, c) { 0.1 } else { 0. };
                let block = if self.blocked(i, c) { 0.5 } else { 0. };
                let s = judge(&self.facts, self.side, c, tactic) + kind[c.act] + rng.draw() * 1e-4 + hold - block;
                if s > best.0 {
                    best = (s, n)
                }
            }
            best.1
        })
    }
}
/// Choose one option index per actor: the side's three robots, the human player, then the button.
pub fn decide(g: &World<'_>, side: usize, options: &[Vec<Candidate>; 5], rng: &mut Random) -> [usize; 5] {
    assert!(options.iter().all(|o| !o.is_empty()), "an actor has no option");
    let s = Snapshot::new(g, side, options);
    match &g.brain[side] {
        Brain::Coach(p, joint) => s.learned(p, *joint, rng),
        Brain::PublicManual => s.manual(&Tactic::default(), rng),
        _ => panic!("legacy brains decide one actor at a time"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Both sides alike apart from the half turn, midway through the match.
    fn world<'a>() -> World<'a> {
        let mut g = World::new([0, 1, 2, 0, 1, 2], [Brain::Manual, Brain::Manual], 1, Rules::default());
        g.t = 50.;
        for b in &mut g.balls {
            b.at = At::Floor;
            b.p = BONUS
        }
        for h in &mut g.human {
            h.elec = 200
        }
        for (i, b) in g.bots.iter_mut().enumerate() {
            let k = i % 3;
            b.b.p = w(i / 3, [v(4., 3.), v(6., 2.), v(10., 2.5)][k]);
            b.b.vel = V::ZERO;
            b.ball = None;
            b.elec = 10 * (k + 1);
            b.job = Job { act: WAIT, id: k, p: b.b.p };
            b.last = WAIT;
            b.exited = true
        }
        g
    }
    /// The coach replaces these inputs, so a leak from them would show as NaN.
    fn option(act: usize, id: usize, p: V, qty: f64) -> Candidate {
        Candidate { act, id, p, qty, x: [f64::NAN; F] }
    }
    fn options(side: usize) -> [Vec<Candidate>; 5] {
        let foe = 3 - side * 3;
        std::array::from_fn(|i| match i {
            0..=2 => vec![
                option(WAIT, i, w(side, WAITS[i]), i as f64 / 3.),
                option(FLOOR_BALL, 0, w(side, v(7., 3.)), 1.),
                option(FLOOR_BALL, 1, w(side, v(11., 4.)), 1.),
                option(OWN_TANK, 0, w(side, TANK + v(0.866, -0.5) * 1.14), 10. * (i + 1) as f64),
                option(SHADOW, foe, w(1 - side, v(4., 3.)), 0.9),
            ],
            3 => vec![option(HUMAN_WAIT, 0, w(side, BOX), 0.), option(POUR, 0, w(side, BOX), 0.8)],
            _ => vec![option(BUTTON_WAIT, 0, w(side, BOX), 1.)],
        })
    }
    /// Every number available to either evaluator.
    fn inputs(g: &World, side: usize, options: &[Vec<Candidate>; 5]) -> Vec<f64> {
        let s = Snapshot::new(g, side, options);
        let mut all = vec![];
        for i in 0..5 {
            for (a, c) in s.options[i].iter().enumerate() {
                all.extend(s.single(i, c));
                all.push(judge(&s.facts, side, c, &Tactic { shadow: 1., ..Tactic::default() }));
                for j in (0..5).filter(|&j| j != i) {
                    for b in 0..s.options[j].len() {
                        let mut out = [0.; RELATION];
                        s.relation(i, a, j, b, &mut out);
                        all.extend(out)
                    }
                }
            }
        }
        all
    }
    fn same(a: &[f64], b: &[f64]) {
        assert_eq!(a.len(), b.len());
        for (n, (a, b)) in a.iter().zip(b).enumerate() {
            assert!((a - b).abs() < 1e-9, "input {n}: {a} and {b}")
        }
    }
    /// Synthetic weights: (row, None for the bias or an input, value).
    fn policy(rows: usize, set: &[(usize, Option<usize>, f64)]) -> Policy {
        let width = 3 * WIDTH + 5;
        let mut weights = vec![0.; rows * width];
        for &(row, input, value) in set {
            weights[row * width + input.map_or(0, |n| n + 1)] = value
        }
        serde_json::from_value(serde_json::json!({"actions": rows, "features": WIDTH, "weights": weights})).unwrap()
    }
    #[test]
    fn habits_share_out_places_and_hold_jobs() {
        let g = world();
        let at = w(0, STATION[0]);
        let o: [Vec<Candidate>; 5] = std::array::from_fn(|i| match i {
            0 | 1 => vec![option(WAIT, i, w(0, WAITS[i]), 0.), option(FLOOR_BALL, 0, w(0, v(7., 3.)), 1.), option(FLOOR_BALL, 1, w(0, v(11., 4.)), 1.)],
            2 => vec![option(WAIT, 2, w(0, WAITS[2]), 0.)],
            3 => vec![option(HUMAN_WAIT, 0, w(0, BOX), 0.)],
            _ => vec![option(BUTTON_WAIT, 0, w(0, BOX), 1.)],
        });
        let s = Snapshot::new(&g, 0, &o);
        // One ball for two robots always clashes. One place clashes only for close arrivals.
        assert_eq!(s.clash(&o[0][1], 0., &o[1][1], 0.9), 1.);
        assert_eq!(s.clash(&o[0][1], 0., &o[1][2], 0.), 0.);
        let (c, d) = (option(BOX_ELEC, 0, at, 1.), option(BOX_BALL, 0, at, 1.));
        assert_eq!(s.clash(&c, 0., &d, 0.), 1.);
        assert_eq!(s.clash(&c, 0., &d, 0.5), 0.);
        // Two robots that both like balls take different ones when spacing is on.
        let (width, mut rng) = (3 * WIDTH + 5, Random(3));
        let mut v = serde_json::to_value(founder(true, Habits { hold: 0., space: 1. })).unwrap();
        v["weights"][FLOOR_BALL * width] = serde_json::json!(2.);
        let p: Policy = serde_json::from_value(v).unwrap();
        for _ in 0..40 {
            let pick = s.learned(&p, true, &mut rng);
            assert!(pick[0] > 0 && pick[1] > 0 && pick[0] != pick[1], "{pick:?}")
        }
        // Holding keeps the present job in both modes. No habits is the zero founder.
        for joint in [false, true] {
            let p = founder(joint, Habits { hold: 1., space: 0. });
            for _ in 0..20 {
                assert_eq!(s.learned(&p, joint, &mut rng)[..2], [0, 0])
            }
            assert_eq!(founder(joint, Habits::default()), Policy::new(if joint { 2 * A } else { A }, WIDTH))
        }
    }
    #[test]
    fn hidden_facts_reach_neither_evaluator() {
        // Every individual row weighs all inputs, so a leak could move a choice.
        let set: Vec<_> = (0..A).flat_map(|r| (0..WIDTH).map(move |n| (r, Some(n), ((r * 31 + n * 17) % 13) as f64 / 13. - 0.5))).collect();
        let (single, joint) = (policy(A, &set), policy(2 * A, &set));
        for side in 0..2 {
            let mut g = world();
            let o = options(side);
            let choose = |g: &World, brain: usize| {
                let s = Snapshot::new(g, side, &o);
                let mut rng = Random(7);
                match brain {
                    0 => s.learned(&single, false, &mut rng),
                    1 => s.learned(&joint, true, &mut rng),
                    _ => s.manual(&Tactic::default(), &mut rng),
                }
            };
            let before = inputs(&g, side, &o);
            let picks = [0, 1, 2].map(|b| choose(&g, b));
            for b in &mut g.bots {
                b.form *= 1.5;
                b.stop_for_test()
            }
            for b in &mut g.bots[3 - side * 3..6 - side * 3] {
                b.elec = 49;
                b.job = Job { act: OWN_TANK, id: 0, p: V::ZERO };
                b.last = HIGH;
                b.work = 0.7;
                b.k = ROSTER[5]
            }
            g.human[1 - side].act = POUR;
            g.human[1 - side].busy = true;
            assert_eq!(before, inputs(&g, side, &o));
            assert_eq!(picks, [0, 1, 2].map(|b| choose(&g, b)))
        }
    }
    #[test]
    fn public_facts_reach_both_evaluators() {
        for side in 0..2 {
            let mut g = world();
            let o = options(side);
            let before = inputs(&g, side, &o);
            let shadow = |g: &World| {
                let s = Snapshot::new(g, side, &o);
                let c = &s.options[0][4];
                (s.single(0, c), judge(&s.facts, side, c, &Tactic { shadow: 1., ..Tactic::default() }))
            };
            let empty = shadow(&g);
            g.bots[3 - side * 3].ball = Some(0);
            let held = shadow(&g);
            assert_ne!(empty.0, held.0);
            assert_ne!(empty.1, held.1);
            g.bots[3 - side * 3].ball = None;
            assert_eq!(before, inputs(&g, side, &o));
            g.bots[side * 3].elec += 20;
            assert_ne!(before, inputs(&g, side, &o))
        }
    }
    #[test]
    fn legacy_inputs_keep_the_true_pace() {
        let g = world();
        let c = Candidate { x: base(&g, 0), ..option(OWN_TANK, 0, w(0, v(4., 6.)), 10.) };
        assert!(robot_x(&g, 0, &c, 1.05)[0] > robot_x(&g, 0, &c, 1.)[0])
    }
    #[test]
    fn inputs_are_bounded_and_mirrored() {
        let g = world();
        let (red, blue) = (options(0), options(1));
        same(&inputs(&g, 0, &red), &inputs(&g, 1, &blue));
        let s = Snapshot::new(&g, 0, &red);
        for i in 0..5 {
            for (a, c) in s.options[i].iter().enumerate() {
                let x = s.single(i, c);
                assert_eq!(x.len(), WIDTH);
                assert!(x.iter().all(|x| x.abs() <= 1.));
                let mut out = [0.; RELATION];
                s.relation(i, a, (i + 1) % 5, 0, &mut out);
                assert!(out.iter().all(|x| x.abs() <= 1.))
            }
        }
    }
    #[test]
    fn robot_numbers_carry_no_information() {
        let mut g = world();
        let mut o = options(0);
        let rows = |g: &World, o: &[Vec<Candidate>; 5], i: usize, j: usize| {
            let s = Snapshot::new(g, 0, o);
            let mut out = [0.; RELATION];
            s.relation(i, 1, j, 2, &mut out);
            [s.single(i, &s.options[i][1]), out.to_vec()].concat()
        };
        let before = [rows(&g, &o, 0, 1), rows(&g, &o, 1, 0), rows(&g, &o, 2, 0)];
        g.bots.swap(0, 1);
        o.swap(0, 1);
        let after = [rows(&g, &o, 1, 0), rows(&g, &o, 0, 1), rows(&g, &o, 2, 1)];
        for (a, b) in before.iter().zip(&after) {
            same(a, b)
        }
    }
    #[test]
    fn a_pair_value_can_beat_two_better_single_tasks() {
        // Arbitrary labels and weights. The first action gains only if the partner does the second.
        let single = [(WAIT, None, 1.)];
        let both = [(WAIT, None, 1.), (A + FLOOR_BALL, Some(BOX_BALL), 3.)];
        let (alone, unpaired, paired) = (policy(A, &single), policy(2 * A, &single), policy(2 * A, &both));
        for side in 0..2 {
            let wait = option(WAIT, 3, w(side, WAITS[3]), 1.);
            let o = [
                vec![wait, option(FLOOR_BALL, 0, w(side, v(7., 3.)), 1.)],
                vec![wait, option(BOX_BALL, 0, w(side, STATION[0]), 1.)],
                vec![wait],
                vec![option(HUMAN_WAIT, 0, w(side, BOX), 0.)],
                vec![option(BUTTON_WAIT, 0, w(side, BOX), 1.)],
            ];
            let choose = |p: &Policy, joint: bool| {
                let mut g = world();
                g.brain[side] = Brain::Coach(p, joint);
                decide(&g, side, &o, &mut Random(3))
            };
            assert_eq!(choose(&alone, false), [0; 5]);
            assert_eq!(choose(&unpaired, true), [0; 5]);
            assert_eq!(choose(&paired, true), [1, 1, 0, 0, 0])
        }
    }
    #[test]
    fn a_blocked_approach_is_reported_and_expires() {
        let mut g = world();
        let o = options(0);
        let row = |g: &World| {
            let s = Snapshot::new(g, 0, &o);
            [0, 1].map(|a| s.single(0, &s.options[0][a])[F + 23])
        };
        assert_eq!(row(&g), [0., 0.]);
        g.bots[0].avoid = (FLOOR_BALL, 0, g.t + 3.);
        assert_eq!(row(&g), [0., 1.]);
        g.t += 3.;
        assert_eq!(row(&g), [0., 0.])
    }
    #[test]
    fn learned_choices_give_the_current_task_no_bonus() {
        // An advantage smaller than the manual controller's hold must still win.
        let p = policy(A, &[(FLOOR_BALL, None, 0.01)]);
        let mut g = world();
        let mut o = options(0);
        for list in &mut o[..3] {
            list.truncate(2)
        }
        g.brain[0] = Brain::Coach(&p, false);
        assert_eq!(decide(&g, 0, &o, &mut Random(3))[..3], [1; 3]);
    }
}
