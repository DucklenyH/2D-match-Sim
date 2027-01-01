//! One decision for a whole alliance. Every robot and human control that may act proposes its options from one
//! snapshot, and the coach picks the combination with the highest total value: one value per job plus one per
//! ordered pair of jobs. Both sets of rows are trained. Nothing here names a strategy or favours a job.
//!
//! The snapshot holds what the alliance can know: its own robots at their rated figures, their present jobs,
//! where a passer says a note will land, and what is visible of the opponents.
use crate::{coach, coach::*, field::*, world::*};
use drive_coach::assign_tables;
use sim_core::{discovery::{PairRow, Policy, WIDE, Wide}, *};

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
    plan_from(w, &w.bots[i], c, trip(&w.bots[i], c.act, c.p))
}
fn plan_from(w: &World, b: &Bot, c: &Cand, arrive: f64) -> Plan {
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

/// What the single inputs of all options of one robot have in common.
struct Singles<'a> {
    w: &'a World<'a>,
    scene: Scene<'a>,
    /// Where and when a partner's announced pass comes down.
    news: [Option<(V, f64)>; 2],
    air: f64,
    /// From the opponents with a note on.
    rest: [f64; 7],
}
impl<'a> Singles<'a> {
    fn new(w: &'a World, by: usize) -> Self {
        let scene = Scene::new(w, by);
        let (side, foe) = (scene.side, 1 - scene.side);
        let foes = &w.bots[foe * 3..foe * 3 + 3];
        let mean = foes.iter().fold(V::ZERO, |a, b| a + own(side, b.b.p)) * (1. / 3.);
        let mut news = [None; 2];
        for (slot, i) in news.iter_mut().zip((side * 3..side * 3 + 3).filter(|&i| i != by)) {
            if let Some(j) = w.bots[i].job && j.act == PASS {
                let k = Cand { by: i, act: PASS, target: j.target, p: j.p, aux: j.aux, prob: 0., time: 0., x: [0.; FEATURES] };
                *slot = plan(w, Who::Robot(i), &k).out
            }
        }
        let rest = [
            foes.iter().filter(|b| b.note.is_some()).count() as f64 / 1.5 - 1.,
            mean.x / (L / 2.) - 1.,
            mean.y / (W / 2.) - 1.,
            foes.iter().filter(|b| b.stage.is_some()).count() as f64 / 3.,
            w.high[side] as f64 / 3.,
            w.lit[side].iter().filter(|l| **l).count() as f64 / 3.,
            w.traps[side].iter().filter(|t| **t).count() as f64 / 3.,
        ];
        Singles { w, scene, news, air: airborne(w, side) / 2., rest }
    }
    /// The inputs, and the trip to the working spot.
    fn inputs(&self, c: &Cand) -> ([f64; JOINT_WIDTH], f64) {
        let side = self.scene.side;
        let go = trip(self.scene.me, c.act, c.p);
        let at = own(side, c.p);
        let wait = landing(self.w, c);
        // The pass a partner has announced last, if it comes down near this place.
        let mut news = (0., 0.);
        if c.act <= PARK || c.act == MEET {
            for out in self.news.into_iter().flatten() {
                let near = lands(Some(out), c.p);
                if near > news.0 {
                    news = (near, (go - out.1) / 4.)
                }
            }
        }
        let mut x = [0.; JOINT_WIDTH];
        x[..coach::WIDTH].copy_from_slice(&self.scene.inputs(c, go));
        x[coach::WIDTH..coach::WIDTH + 7].copy_from_slice(&[
            at.x / (L / 2.) - 1.,
            at.y / (W / 2.) - 1.,
            bit(wait.is_some()),
            wait.map_or(0., |t| (t - go) / 3.),
            self.air,
            news.0,
            news.1,
        ]);
        x[coach::WIDTH + 7..].copy_from_slice(&self.rest);
        (x.map(|x| x.clamp(-1., 1.)), go)
    }
}
/// Inputs of one job on its own.
pub fn single(w: &World, c: &Cand) -> [f64; JOINT_WIDTH] {
    Singles::new(w, c.by).inputs(c).0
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
        fade(w.tick),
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
/// Options of one actor as the pair inputs see them, four to a block. A last block that is not full repeats its first option.
struct Block {
    act: [usize; WIDE],
    target: [usize; WIDE],
    px: Wide,
    py: Wide,
    /// The robot's place, or the option's own for the human player.
    from: [V; WIDE],
    arrive: Wide,
    due: Wide,
    out: [Option<(V, f64)>; WIDE],
    /// Chain of a climb, trap or spotlight.
    chain: [Option<usize>; WIDE],
    /// Inputs that depend on one option alone.
    own: [Wide; 8],
}
/// Places of `Block::own` among the pair inputs when it belongs to the first job, and to the second.
const MINE: [usize; 8] = [9, 11, 13, 15, 21, 22, 23, 27];
const YOURS: [usize; 8] = [10, 12, 14, 16, 24, 25, 26, 28];
fn blocks(w: &World, side: usize, a: &Actor, plans: &[Plan], kept: &[usize]) -> Vec<Block> {
    let bot = if let Who::Robot(i) = a.who { Some(&w.bots[i]) } else { None };
    let [s1, s2, s3] = bot.map_or([0.; 3], |b| {
        let s = &b.rated;
        [(s.speed - 4.15) / 0.55, (s.range - 4.2) / 1.4, if s.amp.1 > 0. { (1.1 - s.amp.0) * 2. } else { -1. }]
    });
    let note = bit(bot.is_some_and(|b| b.note.is_some()));
    kept.chunks(WIDE).map(|ids| {
        let id: [usize; WIDE] = std::array::from_fn(|n| *ids.get(n).unwrap_or(&ids[0]));
        let (c, t) = (id.map(|n| &a.options[n]), id.map(|n| plans[n]));
        let own = std::array::from_fn(|n| {
            [t[n].due / 3. - 1., c[n].prob * 2. - 1., bit(a.now && id[n] == 0), note, s1, s2, s3, own(side, c[n].p).x / (L / 2.) - 1.]
                .map(|x: f64| x.clamp(-1., 1.))
        });
        let own: [[f64; 8]; WIDE] = own;
        Block {
            act: c.map(|c| c.act),
            target: c.map(|c| c.target),
            px: c.map(|c| c.p.x),
            py: c.map(|c| c.p.y),
            from: c.map(|c| bot.map_or(c.p, |b| b.b.p)),
            arrive: t.map(|t| t.arrive),
            due: t.map(|t| t.due),
            out: t.map(|t| t.out),
            chain: c.map(|c| matches!(c.act, CLIMB | TRAP | SPOT).then_some(c.target / 2)),
            own: std::array::from_fn(|k| own.map(|o| o[k])),
        }
    }).collect()
}
fn each(f: impl FnMut(usize) -> f64) -> Wide {
    std::array::from_fn(f)
}
/// For every kept option of one actor (rows) what it gains from every kept option of the other (columns), padded to
/// whole blocks. The inputs are those of `relation` in the tests, where their meaning is written out.
fn gains(rows: &[PairRow<4>], context: &[f64; CONTEXT], robots: bool, a: &[Block], count: usize, b: &[Block]) -> Vec<Wide> {
    let unit = |x: f64| x.clamp(-1., 1.);
    let far = |a: V, b: V| unit(a.dist(b) / 5. - 1.);
    // Groups of eight inputs as `PairRow` wants them: MEET, the pair inputs, two of CONTEXT.
    let mut sets: Vec<[[Wide; 8]; 4]> = b.iter().map(|d| {
        let mut x = [[[0.; WIDE]; 8]; 4];
        for (k, v) in d.own.iter().enumerate() { x.as_flattened_mut()[YOURS[k] + 1] = *v }
        x[3][6] = [context[0]; WIDE];
        x[3][7] = [context[1]; WIDE];
        x
    }).collect();
    let (mut starts, mut act) = (vec![[[[0.; WIDE]; 8]; 3]; b.len()], usize::MAX);
    let mut out = Vec::with_capacity(count * b.len());
    for k in 0..count {
        let (c, i) = (&a[k / WIDE], k % WIDE);
        let row = &rows[c.act[i]];
        if c.act[i] != act {
            act = c.act[i];
            starts.iter_mut().zip(b).for_each(|(start, d)| row.start(&d.act, start))
        }
        let (p, from, due) = (v(c.px[i], c.py[i]), c.from[i], c.due[i]);
        let back = far(b[0].from[0], p);
        for ((d, x), start) in b.iter().zip(&mut sets).zip(&starts) {
            let apart = each(|n| { let (x, y) = (p.x - d.px[n], p.y - d.py[n]); (x * x + y * y).sqrt() });
            let near = apart.map(|d| d < 2. * R);
            let twin: [bool; WIDE] = std::array::from_fn(|n| (act, c.target[i]) == (d.act[n], d.target[n]));
            let x = x.as_flattened_mut();
            let mut set = |k: usize, v: Wide| x[k + 1] = v;
            set(0, apart.map(|d| unit(d / 5. - 1.)));
            set(1, near.map(bit));
            set(2, twin.map(bit));
            if robots {
                set(3, each(|n| unit((due - d.due[n]) / 6.)));
                let clash = near.contains(&true) || twin.contains(&true);
                set(4, if !clash { [0.; WIDE] } else { each(|n| if act == PICK && twin[n] { 1. } else if near[n] {
                    (1. - (due - d.due[n]).abs() / APART).max(0.)
                } else { 0. }) });
                // My note lands at the partner's place, and how long after that it gets there, or before it if negative.
                let (mut feeds, mut after) = ([0.; WIDE], [0.; WIDE]);
                if let Some((_, t)) = c.out[i] {
                    feeds = each(|n| lands(c.out[i], v(d.px[n], d.py[n])));
                    after = each(|n| if feeds[n] > 0. { unit((d.arrive[n] - t) / 4.) } else { 0. })
                }
                // The partner's note lands at mine.
                let (mut fed, mut before) = ([0.; WIDE], [0.; WIDE]);
                for n in 0..WIDE {
                    if let Some((_, t)) = d.out[n] {
                        fed[n] = lands(d.out[n], p);
                        if fed[n] > 0. { before[n] = unit((c.arrive[i] - t) / 4.) }
                    }
                }
                set(5, feeds);
                set(6, fed);
                set(7, after);
                set(8, before)
            }
            for (k, v) in MINE.iter().zip(&c.own) { set(*k, [v[i]; WIDE]) }
            // A robot stands at one place whatever its option.
            if k == 0 || !robots {
                set(17, each(|n| far(from, v(d.px[n], d.py[n]))));
                set(19, each(|n| far(from, d.from[n])))
            }
            set(18, if robots { [back; WIDE] } else { each(|n| far(d.from[n], p)) });
            set(20, each(|n| bit(c.chain[i].is_some() && c.chain[i] == d.chain[n])));
            out.push(row.score(start, x.as_chunks().0.try_into().unwrap()))
        }
    }
    out
}
/// For every kept option of two actors, what the first job gains from the second plus the second from the first.
fn pair_table(rows: &[PairRow<4>], context: &[f64; CONTEXT], robots: bool, a: (&[Block], usize), b: (&[Block], usize)) -> Vec<f64> {
    let mine = gains(rows, context, robots, a.0, a.1, b.0);
    let yours = gains(rows, context, robots, b.0, b.1, a.0);
    let (mine, yours) = (mine.as_flattened(), yours.as_flattened());
    let (across, down) = (WIDE * b.0.len(), WIDE * a.0.len());
    (0..a.1).flat_map(|i| (0..b.1).map(move |j| mine[i * across + j] + yours[j * down + i])).collect()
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
    let (mut own, mut plans) = (vec![], vec![]);
    for a in team {
        let singles = Singles::new(w, a.options[0].by);
        let (values, times): (Vec<f64>, Vec<Plan>) = a.options.iter().map(|c| {
            debug_assert_eq!(c.by, a.options[0].by);
            let (x, go) = singles.inputs(c);
            let plan = if let Who::Robot(i) = a.who { plan_from(w, &w.bots[i], c, go) } else { plan(w, a.who, c) };
            (p.score_lanes(c.act, &x), plan)
        }).unzip();
        own.push(values);
        plans.push(times)
    }
    let context = context(w, side, &team[0].options[0]);
    let rows: [PairRow<4>; KINDS] = std::array::from_fn(|k| p.pair_row(KINDS + k, &context[2..]));
    let blocks = |i: usize, kept: &[usize]| blocks(w, side, &team[i], &plans[i], kept);
    let kinds: Vec<Vec<usize>> = team.iter().map(|a| a.options.iter().map(|c| c.act).collect()).collect();
    let robot = |i: usize| matches!(team[i].who, Who::Robot(_));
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
    let best = assign_tables(
        &kinds, KINDS, &own,
        |i, kept, j, others| pair_table(&rows, &context, robot(i) && robot(j), (&blocks(i, kept), kept.len()), (&blocks(j, others), others.len())),
        allowed, || lots.draw(), limit, keep,
    ).expect("four starting places serve three robots");
    (best.choices, best.value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ROSTER, control::Control, draft};

    /// What the first job gains or loses from the second. Same order as `PAIR`, one input at a time.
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

    /// The tables equal the plain sums of `score_lanes` over `relation`, bit for bit, for robots and human controls.
    #[test]
    fn tables_equal_the_plain_pair_values() {
        let mut r = Random(5);
        let p = policy((0..ROWS * (3 * JOINT_WIDTH + 5)).map(|_| r.draw() * 2. - 1.).collect());
        let c = Control::Joint(p.clone());
        let mut kinds = [[false; KINDS]; 2];
        let mut human = false;
        for seed in [3, 4, 5] {
            let mut w = World::new(draft(seed).map(|k| &ROSTER[k]), [&c, &c], seed, false);
            while w.tick < TICKS {
                w.step();
                if w.tick % 50 != 0 || w.tick >= TICKS { continue }
                // So that there is a button to press.
                w.bank = [2; 2];
                for side in 0..2 {
                    let team = w.actors(side);
                    if team.is_empty() { continue }
                    let context = context(&w, side, &team[0].options[0]);
                    let rows: [PairRow<4>; KINDS] = std::array::from_fn(|k| p.pair_row(KINDS + k, &context[2..]));
                    let plans: Vec<Vec<Plan>> = team.iter().map(|a| a.options.iter().map(|c| plan(&w, a.who, c)).collect()).collect();
                    let blocks = |i: usize, kept: &[usize]| blocks(&w, side, &team[i], &plans[i], kept);
                    let plain = |i: usize, a: usize, j: usize, b: usize| {
                        let view = |i: usize, a: usize| (&team[i], &team[i].options[a], &plans[i][a], team[i].now && a == 0);
                        let mut x = [0.; JOINT_WIDTH];
                        x[team[j].options[b].act] = 1.;
                        x[KINDS..KINDS + PAIR].copy_from_slice(&relation(&w, side, view(i, a), view(j, b)));
                        x[KINDS + PAIR..].copy_from_slice(&context);
                        p.score_lanes(KINDS + team[i].options[a].act, &x)
                    };
                    for i in 0..team.len() {
                        for j in 0..i {
                            let robots = [i, j].iter().all(|&k| matches!(team[k].who, Who::Robot(_)));
                            human |= !robots;
                            let ids = |k: usize| (0..team[k].options.len()).rev().collect::<Vec<_>>();
                            let (kept, others) = (ids(i), ids(j));
                            let table = pair_table(&rows, &context, robots, (&blocks(i, &kept), kept.len()), (&blocks(j, &others), others.len()));
                            let mut table = table.into_iter();
                            for &a in &kept {
                                for &b in &others {
                                    kinds[0][team[i].options[a].act] = true;
                                    kinds[1][team[j].options[b].act] = true;
                                    assert_eq!(table.next().unwrap().to_bits(), (plain(i, a, j, b) + plain(j, b, i, a)).to_bits())
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(human && kinds.iter().all(|k| k[PICK] && k[PASS] && k[MEET] && k[CLIMB] && k[NEAR_]), "{kinds:?}")
    }
}
