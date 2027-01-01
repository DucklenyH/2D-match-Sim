//! One decision for a whole alliance. Every robot and human control that may act proposes its options from one
//! snapshot, and the coach picks the combination with the highest total value: one value per job plus one per
//! ordered pair of jobs. Both sets of rows are trained. Nothing here names a strategy or favours a job.
//!
//! The snapshot holds what the alliance can know: its own robots at their rated figures, their present jobs,
//! where a passer says a note will land, and what is visible of the opponents.
use crate::{coach, coach::*, field::*, world::*};
use drive_coach::{Task, assign_bounded};
use sim_core::{discovery::Policy, *};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Who {
    Robot(usize),
    /// The human player at the amplify button.
    Button,
    /// The human player with the high notes.
    Spot,
}
#[derive(Clone, Debug)]
pub struct Actor {
    pub who: Who,
    /// The first option is the present job.
    pub now: bool,
    pub options: Vec<Cand>,
}

/// Facts of two jobs, seen from the first.
const PAIR: usize = 29;
const CONTEXT: usize = 12;
/// Single rows: the 44 inputs of the independent coach, then more. Pair rows: partner's job one-hot, PAIR, CONTEXT.
pub const JOINT_WIDTH: usize = coach::WIDTH + 14;
const _: () = assert!(JOINT_WIDTH == KINDS + PAIR + CONTEXT);
/// Rows of a joint policy.
pub const ROWS: usize = 2 * KINDS;
/// Pair input: how much the two jobs get in each other's way.
pub const CLASH: usize = KINDS + 4;
/// Pair inputs: my note lands at the partner's place; the partner's note lands at mine. From 0 to 1.
pub const FEEDS: usize = KINDS + 5;
pub const FED: usize = KINDS + 6;
/// Options per actor that the search keeps, if coverage of every kind of job allows it.
pub const LIMIT: usize = 14;

/// Optional starting preference for relays. It only sets starting weights: training may strengthen, weaken or
/// reverse them, and neither the margin nor the choice of jobs at run time knows about it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RelayStart {
    /// Which weights the numbers below set. See `relay_founder`.
    pub version: u32,
    /// Total value of a pass and a partner waiting where it lands, split evenly over the two ordered pairs.
    pub relay: f64,
    /// Value of going for an own pass that is still in the air.
    pub catch: f64,
}
pub const RELAY_START: u32 = 1;
/// Single input: the note this job goes for is an own pass in the air.
pub const FLYING: usize = coach::WIDTH + 2;
/// `founder` plus version 1 of the relay preference. A pass or a wait without a fitting partner gets nothing.
pub fn relay_founder(h: Habits, s: RelayStart) -> Policy {
    assert_eq!(s.version, RELAY_START, "unknown version of the relay start");
    assert!([s.relay, s.catch].iter().all(|x| (0. ..=8.).contains(x)), "relay and catch run from 0 to 8");
    let width = 3 * JOINT_WIDTH + 5;
    let mut weights = founder(h).weights().to_vec();
    weights[(KINDS + PASS) * width + 1 + FEEDS] = s.relay / 2.;
    weights[(KINDS + MEET) * width + 1 + FED] = s.relay / 2.;
    weights[PICK * width + 1 + FLYING] = s.catch;
    policy(weights)
}
/// Recorded change of a source's weights before training goes on. Every number is added to what the source has learned,
/// then held within 8. Like the relay start it only moves the starting point.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Nudge {
    /// Which weights the numbers below move. See `nudged`.
    pub version: u32,
    /// As in `RelayStart`: half to PASS with a partner at the landing, half to MEET where a partner's note lands.
    pub relay: f64,
    /// As in `RelayStart`.
    pub catch: f64,
    /// Value of any pass.
    pub pass: f64,
    /// Value of a pass by where the thrower stands now: plus this at the far wall, nothing at the centre line, minus this at home.
    pub far: f64,
}
pub const NUDGE: u32 = 1;
/// Single input: the robot's distance from its own wall, from -1 to 1.
const AWAY: usize = 20;
/// Version 1: five linear weights, all of them in `passing_weights`. Everything else stays exactly.
pub fn nudged(p: &Policy, n: &Nudge) -> Policy {
    assert_eq!(n.version, NUDGE, "unknown version of the nudge");
    assert!([n.relay, n.catch, n.pass, n.far].iter().all(|x| (0. ..=8.).contains(x)), "a nudge runs from 0 to 8");
    let width = 3 * JOINT_WIDTH + 5;
    let mut weights = p.weights().to_vec();
    for (k, by) in [
        ((KINDS + PASS) * width + 1 + FEEDS, n.relay / 2.),
        ((KINDS + MEET) * width + 1 + FED, n.relay / 2.),
        (PICK * width + 1 + FLYING, n.catch),
        (PASS * width, n.pass),
        (PASS * width + 1 + AWAY, n.far),
    ] {
        if by != 0. { weights[k] = (weights[k] + by).clamp(-8., 8.) }
    }
    policy(weights)
}
/// The starting weights treat every robot job alike, passing and awaiting a pass included.
pub fn founder(h: Habits) -> Policy {
    let width = 3 * JOINT_WIDTH + 5;
    let mut weights = vec![0.; ROWS * width];
    for act in (START..=PARK).chain([MEET]) {
        weights[act * width + 1 + KEEPS] = h.hold;
        // Both directions of a pair are added, so each carries half.
        weights[(KINDS + act) * width + 1 + CLASH] = -h.space / 2.
    }
    policy(weights)
}
/// A trained independent coach in the joint layout: every shared job keeps its exact value. The added inputs, the
/// MEET row and all pair rows are zero, so nothing but the choice together is new.
pub fn from_independent(p: &Policy) -> Policy {
    assert!(p.validate(ACTIONS, coach::WIDTH), "not an independent coach");
    let (old, new) = (3 * coach::WIDTH + 5, 3 * JOINT_WIDTH + 5);
    let mut weights = vec![0.; ROWS * new];
    for (from, to) in p.weights().chunks_exact(old).zip(weights.chunks_exact_mut(new)) {
        // Bias and inputs, then twice gain, bias and inputs.
        to[..1 + coach::WIDTH].copy_from_slice(&from[..1 + coach::WIDTH]);
        let (from, to) = (&from[1 + coach::WIDTH..], &mut to[1 + JOINT_WIDTH..]);
        for (a, b) in from.chunks_exact(coach::WIDTH + 2).zip(to.chunks_exact_mut(JOINT_WIDTH + 2)) {
            b[..coach::WIDTH + 2].copy_from_slice(a)
        }
    }
    policy(weights)
}
/// Version of the list below, as saved in files.
pub const ONLY_PASSING: &str = "passing-1";
/// Weights that deal with passing: the PASS and MEET rows, single and pair; PICK's inputs about an own pass in the air;
/// and in the pair rows of other jobs, that the partner passes and that its note lands at my place. Inputs count inside
/// hinges too. The inputs kept in other rows are zero unless a pass is on, so without one those jobs keep their values.
pub fn passing_weights() -> Vec<bool> {
    let width = 3 * JOINT_WIDTH + 5;
    (0..ROWS * width).map(|k| {
        let (row, j) = (k / width, k % width);
        // The input this weight multiplies, in any of the three parts of a row.
        let input = match j {
            0 => None,
            j if j <= JOINT_WIDTH => Some(j - 1),
            j => ((j - 1 - JOINT_WIDTH) % (JOINT_WIDTH + 2)).checked_sub(2),
        };
        let pair = row >= KINDS;
        matches!(row % KINDS, PASS | MEET) || input.is_some_and(|i| if pair { [PASS, FED, FED + 2].contains(&i) }
            else { row == PICK && [FLYING, FLYING + 1].contains(&i) })
    }).collect()
}
/// Name of a run that trained only the rows of climbing, as saved in files.
pub const ONLY_CLIMB: &str = "climb-1";
/// True for every weight of the single and the pair row of climbing.
pub fn climb_weights() -> Vec<bool> {
    let width = 3 * JOINT_WIDTH + 5;
    (0..ROWS * width).map(|k| k / width % KINDS == CLIMB).collect()
}
pub fn free_weights(name: &str) -> Vec<bool> {
    match name { ONLY_PASSING => passing_weights(), ONLY_CLIMB => climb_weights(), _ => panic!("unknown stage {name}") }
}
/// `p` with every weight outside `free` as in `base`.
pub fn hold_fixed(p: &Policy, base: &Policy, free: &[bool]) -> Policy {
    assert!(p.weights().len() == free.len() && base.weights().len() == free.len());
    policy(p.weights().iter().zip(base.weights()).zip(free).map(|((p, b), f)| if *f { *p } else { *b }).collect())
}
/// Version of the crowding move below, as saved in files.
pub const CROWD_PAIR: &str = "pair-1";
/// `from_independent`, with the learned linear cost of crowding moved from the single rows to the clash input of the
/// pair rows, half per direction as in `founder`. The single input knows only the partners' previous jobs, the pair
/// input the jobs being chosen now. Conditions inside hinges stay as learned. MEET and all else stay at zero.
pub fn from_independent_crowd(p: &Policy) -> Policy {
    let width = 3 * JOINT_WIDTH + 5;
    let mut weights = from_independent(p).weights().to_vec();
    for act in START..=PARK {
        let single = act * width + 1 + CROWDS;
        weights[(KINDS + act) * width + 1 + CLASH] = weights[single] / 2.;
        weights[single] = 0.
    }
    policy(weights)
}
fn policy(weights: Vec<f64>) -> Policy {
    serde_json::from_value(serde_json::json!({"actions": ROWS, "features": JOINT_WIDTH, "weights": weights})).unwrap()
}
/// The same policy blind to combinations, for measuring what the pair rows add.
pub fn without_pairs(p: &Policy) -> Policy {
    let mut weights = p.weights().to_vec();
    let half = weights.len() / 2;
    weights[half..].fill(0.);
    policy(weights)
}
/// The same policy that never orders a pass if it has any other option, for measuring what passing is worth. All other
/// values stay as they are, waiting for a pass included.
pub fn without_passes(p: &Policy) -> Policy {
    let mut weights = p.weights().to_vec();
    let width = 3 * JOINT_WIDTH + 5;
    weights[PASS * width..(PASS + 1) * width].fill(0.);
    weights[PASS * width] = -1e6;
    policy(weights)
}

/// When a passed note comes to rest, for a note still in the air.
fn landing(w: &World, c: &Cand) -> Option<f64> {
    match w.notes.get(c.target) {
        Some(Note::Pass { t, .. }) if c.act == PICK => Some((t - w.t()).max(0.)),
        _ => None,
    }
}
/// A job's place and rated times, in seconds from now.
#[derive(Clone, Copy)]
struct Plan {
    arrive: f64,
    due: f64,
    /// Where and when the note it passes comes to rest.
    out: Option<(V, f64)>,
}
fn plan(w: &World, who: Who, c: &Cand) -> Plan {
    let Who::Robot(i) = who else { return Plan { arrive: 0., due: 0., out: None } };
    let b = &w.bots[i];
    let arrive = trip(b, c.act, c.p);
    // As in the single inputs: work already begun, or a place on the chain, counts as done.
    let begun = b.job.is_some_and(|j| j.working && (j.act, j.target) == (c.act, c.target)) || b.stage.is_some() && c.act == CLIMB;
    let due = arrive.max(landing(w, c).unwrap_or(0.)) + if begun { 0. } else { handling(c.act, &b.rated) };
    let out = (c.act == PASS).then(|| (c.aux, due + c.p.dist(c.aux) / PASS_V + SETTLE));
    Plan { arrive, due, out }
}
/// How near a released note comes to rest to a place: 1 at the spot, 0 from three metres on.
fn lands(out: Option<(V, f64)>, p: V) -> f64 {
    out.map_or(0., |(q, _)| (1. - q.dist(p) / 3.).max(0.))
}

/// Inputs of one job on its own.
pub fn single(w: &World, c: &Cand) -> [f64; JOINT_WIDTH] {
    let me = &w.bots[c.by];
    let (side, foe) = (me.side, 1 - me.side);
    let mut x = [0.; JOINT_WIDTH];
    x[..coach::WIDTH].copy_from_slice(&coach::inputs(w, c.by, c));
    let at = own(side, c.p);
    let wait = landing(w, c);
    let foes = &w.bots[foe * 3..foe * 3 + 3];
    let mean = foes.iter().fold(V::ZERO, |a, b| a + own(side, b.b.p)) * (1. / 3.);
    // The pass a partner has announced last, if it comes down near this place.
    let mut news = (0., 0.);
    if c.act <= PARK || c.act == MEET {
        let arrive = trip(me, c.act, c.p);
        for i in (side * 3..side * 3 + 3).filter(|&i| i != c.by) {
            if let Some(j) = w.bots[i].job && j.act == PASS {
                let k = Cand { act: PASS, target: j.target, p: j.p, aux: j.aux, ..*c };
                let out = plan(w, Who::Robot(i), &k).out;
                let near = lands(out, c.p);
                if near > news.0 {
                    news = (near, (arrive - out.unwrap().1) / 4.)
                }
            }
        }
    }
    x[coach::WIDTH..].copy_from_slice(&[
        at.x / (L / 2.) - 1.,
        at.y / (W / 2.) - 1.,
        bit(wait.is_some()),
        wait.map_or(0., |t| (t - trip(me, c.act, c.p)) / 3.),
        airborne(w, side) / 2.,
        news.0,
        news.1,
        foes.iter().filter(|b| b.note.is_some()).count() as f64 / 1.5 - 1.,
        mean.x / (L / 2.) - 1.,
        mean.y / (W / 2.) - 1.,
        foes.iter().filter(|b| b.stage.is_some()).count() as f64 / 3.,
        w.high[side] as f64 / 3.,
        w.lit[side].iter().filter(|l| **l).count() as f64 / 3.,
        w.traps[side].iter().filter(|t| **t).count() as f64 / 3.,
    ]);
    x.map(|x| x.clamp(-1., 1.))
}
/// Own passes still in the air.
fn airborne(w: &World, side: usize) -> f64 {
    w.notes.iter().zip(&w.passer).filter(|(n, p)| matches!(n, Note::Pass { .. }) && p.is_some_and(|i| i / 3 == side)).count() as f64
}
fn context(w: &World, side: usize, c: &Cand) -> [f64; CONTEXT] {
    let foe = 1 - side;
    let left = |a: usize| if w.amplified(a, w.t()) { (w.amp_end[a] - w.t()) / 10. } else { 0. };
    [
        bit(w.auto()),
        w.rem() / 76.5 - 1.,
        2. * (-w.rem() / 12.).exp() - 1.,
        // Loose notes in the wing and the score difference, as the single inputs give them.
        c.x[13],
        c.x[14],
        w.bank[side] as f64 - 1.,
        left(side),
        left(foe),
        w.supply[side] as f64 / 22.5 - 1.,
        w.bots[side * 3..side * 3 + 3].iter().filter(|b| b.stage.is_some()).count() as f64 / 3.,
        w.bots[side * 3..side * 3 + 3].iter().filter(|b| b.note.is_some()).count() as f64 / 1.5 - 1.,
        airborne(w, side) / 2.,
    ]
    .map(|x| x.clamp(-1., 1.))
}
/// What the first job gains or loses from the second. Same order as `PAIR`.
fn relation(w: &World, side: usize, a: (&Actor, &Cand, &Plan, bool), b: (&Actor, &Cand, &Plan, bool)) -> [f64; PAIR] {
    let ((me, c, m, my_now), (you, d, y, your_now)) = (a, b);
    let bot = |who: Who| if let Who::Robot(i) = who { Some(&w.bots[i]) } else { None };
    let (mine, yours) = (bot(me.who), bot(you.who));
    let robots = mine.is_some() && yours.is_some();
    let far = |a: V, b: V| a.dist(b) / 5. - 1.;
    let (p, q) = (mine.map_or(c.p, |b| b.b.p), yours.map_or(d.p, |b| b.b.p));
    let near = c.p.dist(d.p) < 2. * R;
    let twin = (c.act, c.target) == (d.act, d.target);
    let clash = if !robots {
        0.
    } else if c.act == PICK && twin {
        1.
    } else if near {
        (1. - (m.due - y.due).abs() / APART).max(0.)
    } else {
        0.
    };
    let (feeds, fed) = if robots { (lands(m.out, d.p), lands(y.out, c.p)) } else { (0., 0.) };
    let chain = |c: &Cand| matches!(c.act, CLIMB | TRAP | SPOT).then_some(c.target / 2);
    let skill = |b: Option<&Bot>| b.map_or([0.; 3], |b| {
        let s = &b.rated;
        [(s.speed - 4.15) / 0.55, (s.range - 4.2) / 1.4, if s.amp.1 > 0. { (1.1 - s.amp.0) * 2. } else { -1. }]
    });
    let ([s1, s2, s3], [t1, t2, t3]) = (skill(mine), skill(yours));
    [
        far(c.p, d.p),
        bit(near),
        bit(twin),
        if robots { (m.due - y.due) / 6. } else { 0. },
        clash,
        feeds,
        fed,
        // How long after the landing the receiver gets there, or before it if negative.
        if feeds > 0. { (y.arrive - m.out.unwrap().1) / 4. } else { 0. },
        if fed > 0. { (m.arrive - y.out.unwrap().1) / 4. } else { 0. },
        m.due / 3. - 1.,
        y.due / 3. - 1.,
        c.prob * 2. - 1.,
        d.prob * 2. - 1.,
        bit(my_now),
        bit(your_now),
        bit(mine.is_some_and(|b| b.note.is_some())),
        bit(yours.is_some_and(|b| b.note.is_some())),
        far(p, d.p),
        far(q, c.p),
        far(p, q),
        bit(chain(c).is_some() && chain(c) == chain(d)),
        s1,
        s2,
        s3,
        t1,
        t2,
        t3,
        own(side, c.p).x / (L / 2.) - 1.,
        own(side, d.p).x / (L / 2.) - 1.,
    ]
    .map(|x| x.clamp(-1., 1.))
}
/// One option per actor, by the highest total value. Exact ties are drawn from `lots`.
pub fn choose(w: &World, side: usize, team: &[Actor], p: &Policy, lots: &mut Random) -> Vec<usize> {
    search(w, side, team, p, lots, LIMIT).0
}
/// The same with another shortlist length, and the value found. `usize::MAX` tries everything.
pub fn search(w: &World, side: usize, team: &[Actor], p: &Policy, lots: &mut Random, limit: usize) -> (Vec<usize>, f64) {
    if team.is_empty() {
        return (vec![], 0.);
    }
    let tasks: Vec<Vec<Task>> = team.iter()
        .map(|a| a.options.iter().map(|c| Task { kind: c.act, features: single(w, c).to_vec() }).collect())
        .collect();
    let plans: Vec<Vec<Plan>> = team.iter().map(|a| a.options.iter().map(|c| plan(w, a.who, c)).collect()).collect();
    let context = context(w, side, &team[0].options[0]);
    let view = |i: usize, a: usize| (&team[i], &team[i].options[a], &plans[i][a], team[i].now && a == 0);
    // Two robots cannot start on one spot. Every other combination is physically possible.
    let allowed = |ids: &[usize]| (0..ids.len()).all(|i| (0..i).all(|j| {
        let (c, d) = (&team[i].options[ids[i]], &team[j].options[ids[j]]);
        c.act != START || d.act != START || c.target != d.target
    }));
    // The worth of a landing lies in what the partner does, so its own value must not hide it.
    let keep = |i: usize, a: usize| {
        let c = &team[i].options[a];
        matches!(c.act, PASS | MEET) || landing(w, c).is_some()
    };
    let best = assign_bounded(
        &tasks, KINDS, JOINT_WIDTH,
        |row, x| p.score_lanes(row, x),
        |i, a, j, b, out| {
            out[..PAIR].copy_from_slice(&relation(w, side, view(i, a), view(j, b)));
            out[PAIR..].copy_from_slice(&context)
        },
        allowed, || lots.draw(), limit, keep,
    ).expect("four starting places serve three robots");
    (best.choices, best.value)
}
