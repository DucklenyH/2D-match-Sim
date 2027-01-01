//! Candidates, observations, the learned ranking and a hand-written comparison controller.
use crate::field::*;
use crate::world::*;
use sim_core::{Random, V, discovery::Policy};

pub const FEATURES: usize = 20;
pub const FEATURE_NAMES: [&str; FEATURES] = [
    "own load", "own hub lit", "time to hub change", "time left", "endgame", "auto", "score margin",
    "partners on this action", "reserve in own zone", "own shooter", "own climb points", "travel time",
    "quantity", "share of job while hub counts", "slack after job", "partner at target", "opponent at target",
    "same as now", "how far up field", "quantity per second",
];

/// One feasible (action, target) with the numbers both controllers see.
#[derive(Clone, Copy, Debug)]
pub struct Cand {
    pub action: u8,
    pub target: u8,
    pub qty: f64,
    pub travel: f64,
    pub work: f64,
    pub win: f64,
    pub partner: f64,
    pub rival: f64,
    pub same: bool,
    /// Where the job happens, as `World::place` says.
    pub at: V,
    pub x: [f64; FEATURES],
}

pub enum Brain {
    /// Learned ranking. Actions in the mask are switched off (for ablation only).
    Learned(Policy, u16),
    /// Shared alliance coach, trained by evolution strategy. See `coach`.
    Coach(Policy),
    /// Joint three-robot alliance coach per DRIVE-COACH.md. See `coach_joint`.
    /// When `pairs` is true the policy has `2 * ACTIONS` rows; when false (ablation
    /// or retrained no-pairs control) only rows `0..ACTIONS` are scored.
    JointCoach { policy: Policy, pairs: bool },
    /// Diagnostic, not learned: a joint coach whose robots are sent to the tower by a plan. See `climb`.
    Climber { policy: Policy, pairs: bool, plan: crate::climb::Plan },
    /// Diagnostic, not learned: the policy with the hand-written finish on the tower.
    Finisher(Policy),
    /// Hand-written margin per second. The flag allows passing.
    Manual { passes: bool },
    /// Always this action when feasible, else the manual choice. For checks.
    Forced(u8),
}

fn view(w: &World, i: usize) -> [f64; FEATURES] {
    let side = i / 3;
    let hw = w.hw[i];
    let t = w.t;
    let lit = w.active(side);
    let left = w.left();
    let mut x = [0.; FEATURES];
    x[0] = w.bots[i].load.len() as f64 / hw.hopper as f64 * 2. - 1.;
    x[1] = if lit { 1. } else { -1. };
    x[2] = (until_change(side, w.winner, t) / 25.).clamp(0., 1.);
    x[3] = if w.auto() { left / 20. } else { left / 140. } * 2. - 1.;
    x[4] = if w.auto() { 0. } else { 1. - (left / 30.).min(1.) };
    x[5] = if w.auto() { 1. } else { -1. };
    x[6] = ((w.score[side] - w.score[1 - side]) as f64 / 60.).tanh();
    x[8] = (w.zone_stock[side] as f64 / 80.).min(1.);
    x[9] = ((hw.shoot - 9.) / 5.).clamp(-1., 1.);
    x[10] = (1..=3usize).filter(|&l| hw.climb_time[l - 1] > 0.).max().unwrap_or(0) as f64 / 3.;
    x
}

/// Fuel that is not in cells: in each chute, and on the floor between the zones. One count serves a whole decision.
#[derive(Clone, Copy)]
pub(crate) struct Loose {
    pub chute: [usize; 2],
    pub middle: usize,
}
impl Loose {
    pub fn count(w: &World) -> Self {
        let mut n = Loose { chute: [0; 2], middle: 0 };
        for b in &w.balls {
            match b.st {
                St::Chute(s) => n.chute[s as usize] += 1,
                St::Floor if (BACK..W - BACK).contains(&b.p.x) => n.middle += 1,
                _ => {}
            }
        }
        n
    }
}
thread_local! {
    /// Emptied lists to fill again. They are large enough that the system would map and clear fresh memory each time.
    static SPARE: std::cell::RefCell<Vec<Vec<Cand>>> = const { std::cell::RefCell::new(vec![]) };
}
pub(crate) fn recycle(lists: impl IntoIterator<Item = Vec<Cand>>) {
    SPARE.with_borrow_mut(|s| {
        for mut list in lists {
            if s.len() < 3 {
                list.clear();
                s.push(list)
            }
        }
    })
}
/// Makes the candidates of one robot from what they have in common.
struct Maker<'a> {
    w: &'a World<'a>,
    i: usize,
    x: [f64; FEATURES],
    /// Jobs of the partners and where they happen.
    partners: [(u8, V); 2],
    out: Vec<Cand>,
}
impl<'a> Maker<'a> {
    fn new(w: &'a World, i: usize, room: usize) -> Self {
        let mut j = (i / 3 * 3..i / 3 * 3 + 3).filter(|&j| j != i);
        let partners = std::array::from_fn(|_| {
            let j = j.next().unwrap();
            (w.bots[j].choice.action, w.place(j, w.bots[j].choice))
        });
        Self { w, i, x: view(w, i), partners, out: Vec::with_capacity(room) }
    }
    /// `p` is the place of `c`.
    fn put(&mut self, c: Choice, p: V, qty: f64, travel: f64, work: f64) {
        let (w, i) = (self.w, self.i);
        let side = i / 3;
        let (mut partner, mut kin, mut rival) = (0, 0, 0);
        for (action, q) in &self.partners {
            // Partners talk: use their target.
            partner += (q.dist(p) < 1.2 && c.action != CLIMB) as u8;
            kin += (*action == c.action) as u8;
        }
        for o in &w.bots[(1 - side) * 3..(1 - side) * 3 + 3] {
            rival += (o.b.p.dist(p) < 1.6 && c.action != MARK) as u8
        }
        let same = w.bots[i].choice == c && !w.bots[i].done;
        let win = w.window(side, w.t + travel, w.t + travel + work.max(0.5));
        let (partner, rival) = ((partner as f64 / 2.).min(1.), (rival as f64 / 2.).min(1.));
        let mut x = self.x;
        x[7] = kin as f64 / 2.;
        x[11] = (travel / 6.).min(1.);
        x[12] = (qty / 30.).min(1.);
        x[13] = win;
        x[14] = ((w.left() - travel - work) / 15.).clamp(-1., 1.);
        x[15] = partner;
        x[16] = rival;
        x[17] = if same { 1. } else { -1. };
        x[18] = rel(side, p).x / W * 2. - 1.;
        x[19] = (qty / (travel + work + 0.5) / 6.).min(1.);
        self.out.push(Cand { action: c.action, target: c.target, qty, travel, work, win, partner, rival, same, at: p, x });
    }
}

/// Every legal and possible job of robot `i`. Nothing is left out because it looks bad.
pub fn candidates(w: &World, i: usize) -> Vec<Cand> {
    candidates_with(w, i, &Loose::count(w))
}
pub(crate) fn candidates_with(w: &World, i: usize, loose: &Loose) -> Vec<Cand> {
    let side = i / 3;
    let hw = w.hw[i];
    let me = &w.bots[i];
    let (p, load, auto) = (me.b.p, me.load.len(), w.auto());
    let mut m = Maker::new(w, i, 0);
    m.out = SPARE.with_borrow_mut(|s| s.pop()).unwrap_or_else(|| Vec::with_capacity(140));
    let climbing = !matches!(me.tower, Tower::Off);
    let down = if climbing { 2. } else { 0. };
    let time = |goal: V| {
        down + if goal.dist(p) < 0.3 { 0. } else { route(p, goal, hw.speed, hw.tall, &w.busy[i]).0 }
    };
    let space = hw.hopper - load;
    for k in 0..CELLS {
        let c = |a: u8| Choice { action: a, target: k as u8 };
        let q = rel(side, cell_center(k));
        let n = w.stock(i, cell(q)) as usize;
        let own_x = cell_center(k).x;
        if n == 0 || auto && own_x > W / 2. + 0.7 || me.skip.iter().any(|s| s.0 == k as u8 && s.1 > w.t) {
            continue;
        }
        let travel = time(q);
        // Sweeping speed limits scattered fuel, the mechanism limits dense fuel.
        let rate = hw.intake.min(1.5 + n as f64 * 0.45);
        if space > 0 {
            let get = n.min(space) as f64;
            m.put(c(COLLECT), q, get, travel, get / rate);
        }
        if own_x < LINE {
            let all = (n + load) as f64;
            m.put(c(SWEEP_SCORE), q, all, travel, (n as f64 / rate).max(all / hw.shoot));
        } else if own_x > BACK {
            m.put(c(SWEEP_PASS), q, (n + load) as f64, travel, (n as f64 / rate).max((n + load) as f64 / hw.shoot / 0.85));
        }
    }
    for k in 0..6 {
        if load > 0 {
            // Both jobs happen at the same spot.
            let q = w.place(i, Choice { action: SCORE, target: k });
            let travel = time(q);
            for a in [SCORE, STAGE] {
                let c = Choice { action: a, target: k };
                m.put(c, q, load as f64, travel, if a == SCORE { 0.4 + load as f64 / hw.shoot } else { 1. });
            }
        }
    }
    if load > 0 {
        for k in 0..5 {
            let c = Choice { action: PASS, target: k };
            let q = w.place(i, c);
            let d = (p.dist(q) - PASS_REACH).max(0.) / hw.speed;
            let own = rel(side, p).x < LINE - R;
            // Out of an own passage a robot must first get clear.
            if own || rel(side, p).x > BACK {
                m.put(c, q, load as f64, down + d, load as f64 / hw.shoot / 0.85);
            }
        }
    }
    if !auto {
        for k in 0..3 {
            let c = Choice { action: MARK, target: k };
            let o = &w.bots[(1 - side) * 3 + k as usize];
            if o.tower == Tower::Off {
                let q = w.place(i, c);
                m.put(c, q, o.load.len() as f64, time(q), 3.);
            }
        }
        for k in 0..4u8 {
            if hw.tall && (k == 0 || k == 3) {
                continue;
            }
            // G419: a partner on the matching passage makes this one a foul.
            let pair = 3 - k;
            let taken = (side * 3..side * 3 + 3).any(|j| j != i && w.bots[j].choice == Choice { action: BLOCK, target: pair });
            if !taken {
                let c = Choice { action: BLOCK, target: k };
                let q = w.place(i, c);
                m.put(c, q, 0., time(q), 3.);
            }
        }
    }
    let top = if auto { 1 } else { 3 };
    if let Some(slot) = w.slot(i) {
        let q = World::slot_place(side, slot);
        for l in 1..=top {
            if hw.climb_time[l as usize - 1] <= 0. {
                continue;
            }
            let c = Choice { action: CLIMB, target: l };
            let on = matches!(me.tower, Tower::Going { .. } | Tower::On { .. });
            let mut work = w.climb_seconds(i, l);
            if let Tower::Going { from, level, .. } = me.tower
                && level == l
            {
                work = (work - (w.t - from)).max(0.)
            }
            let low = matches!(me.tower, Tower::On { level, .. } | Tower::Going { level, .. } if level > l);
            let travel = if on && !low { 0. } else { down + route(p, q, hw.speed, hw.tall, &w.busy[i]).0 };
            let points = if auto { 15. } else { l as f64 * 10. };
            m.put(c, q, points * hw.climb_ok, travel, work);
        }
    }
    let chute = loose.chute[side];
    if chute > 0 && space > 0 {
        let c = Choice { action: OUTPOST, target: 0 };
        let (q, get) = (w.place(i, c), chute.min(space) as f64);
        m.put(c, q, get, time(q), get / 8.);
    }
    if m.out.is_empty() {
        let c = Choice { action: STAGE, target: 1 };
        m.put(c, w.place(i, c), 0., 0., 1.);
    }
    m.out
}
const PASS_REACH: f64 = 9.2;

/// Base features for a single `(actor, choice)` without calling `candidates`, used for locked continuations.
pub(crate) fn fallback_cand(w: &World, i: usize, c: Choice, travel: f64, work: f64) -> Cand {
    let mut m = Maker::new(w, i, 1);
    m.put(c, w.place(i, c), w.bots[i].load.len() as f64, travel, work);
    m.out[0]
}

/// Adds legal `BLOCK` targets that `candidates` omitted solely because a partner's
/// *previous* job blocked the matching passage (G419). Joint selection checks G419
/// across proposed assignments simultaneously in `coach_joint::joint_allowed`.
pub(crate) fn add_joint_blocks(w: &World, i: usize, out: &mut Vec<Cand>) {
    if w.auto() {
        return;
    }
    let hw = w.hw[i];
    let me = &w.bots[i];
    let mut m = Maker::new(w, i, 1);
    let down = if !matches!(me.tower, Tower::Off) { 2. } else { 0. };
    for k in 0..4u8 {
        if hw.tall && (k == 0 || k == 3) {
            continue;
        }
        if out.iter().any(|c| c.action == BLOCK && c.target == k) {
            continue;
        }
        let c = Choice { action: BLOCK, target: k };
        let goal = w.place(i, c);
        let travel = down + if goal.dist(me.b.p) < 0.3 { 0. } else { route(me.b.p, goal, hw.speed, hw.tall, &w.busy[i]).0 };
        m.put(c, goal, 0., travel, 3.);
    }
    out.append(&mut m.out)
}

/// Holding the rival zone, for joint coaches with the rows for it. The quantity is the fullest rival's load.
pub(crate) fn zone_cand(w: &World, i: usize) -> Cand {
    let (hw, me) = (w.hw[i], &w.bots[i]);
    let c = Choice { action: MARK, target: ZONE };
    let down = if matches!(me.tower, Tower::Off) { 0. } else { 2. };
    let travel = down + route(me.b.p, w.place(i, c), hw.speed, hw.tall, &w.busy[i]).0;
    let foe = (1 - i / 3) * 3;
    let most = w.bots[foe..foe + 3].iter().map(|o| o.load.len()).max().unwrap();
    let mut m = Maker::new(w, i, 1);
    m.put(c, w.place(i, c), most as f64, travel, 3.);
    m.out[0]
}

/// The person at the outpost. Uses the view of the alliance through its middle robot.
pub fn human_candidates(w: &World, side: usize) -> Vec<Cand> {
    let i = side * 3 + 1;
    let mut m = Maker::new(w, i, 3);
    (m.x[0], m.x[9], m.x[10]) = (0., 0., 0.);
    let n = w.balls.iter().filter(|b| b.st == St::Chute(side as u8)).count() as f64;
    for (a, work) in [(THROW, n / w.physics.human_rate), (DUMP, n / 6.), (KEEP, 2.)] {
        let c = Choice { action: a, target: 0 };
        m.put(c, w.place(i, c), n, 0., work);
        let c = m.out.last_mut().unwrap();
        c.same = w.human[side] == a;
        c.x[17] = if c.same { 1. } else { -1. };
        // Share of nearby robots that could take a load here.
        c.x[7] = 0.;
    }
    m.out
}

/// True when this controller chooses all three robots simultaneously via `joint_decision`.
pub fn is_joint(brain: &Brain) -> bool {
    matches!(brain, Brain::JointCoach { .. } | Brain::Climber { .. })
}

/// Alliance-wide joint selection across all three robots for `Brain::JointCoach`.
/// Returns `None` for non-joint brains or when no robot on `side` is due to decide.
pub fn joint_decision(w: &World, side: usize, brain: &Brain, rng: &mut Random) -> Option<[Choice; 3]> {
    match brain {
        Brain::JointCoach { policy, pairs } => crate::coach_joint::joint_decision(w, side, policy, *pairs, rng),
        Brain::Climber { policy, pairs, plan } => crate::climb::decision(w, side, policy, *pairs, plan, rng),
        _ => None,
    }
}

pub fn choose(w: &World, i: usize, list: &[Cand], brain: &Brain, rng: &mut Random) -> Choice {
    match brain {
        Brain::Coach(p) | Brain::JointCoach { policy: p, .. } | Brain::Climber { policy: p, .. } => {
            return crate::coach::choose(w, i, list, p, rng);
        }
        _ => {}
    }
    let held = w.t - w.bots[i].chosen < 6.;
    // Ties: one draw per kind of job, a smaller one per target.
    let kind: [f64; ACTIONS] = std::array::from_fn(|_| rng.draw() * 0.02);
    let mut best = (f64::NEG_INFINITY, 0);
    for (n, c) in list.iter().enumerate() {
        let tie = kind[c.action as usize] + rng.draw() * 0.005 + if c.same && held { 0.03 } else { 0. };
        let s = match brain {
            Brain::Learned(p, off) => {
                if off >> c.action & 1 == 1 {
                    -1e6
                } else {
                    p.score(c.action as usize, &c.x)
                }
            }
            Brain::Finisher(p) => match manual(w, i, c, true) {
                m if c.action == CLIMB && m > 100. => m,
                _ => p.score(c.action as usize, &c.x),
            },
            Brain::Manual { passes } => manual(w, i, c, *passes),
            Brain::Forced(a) if *a == c.action => 1e3 - c.travel - 5. * c.partner,
            Brain::Forced(_) => manual(w, i, c, true),
            Brain::Coach(_) | Brain::JointCoach { .. } | Brain::Climber { .. } => unreachable!(),
        };
        if s + tie > best.0 {
            best = (s + tie, n)
        }
    }
    let c = &list[best.1];
    Choice { action: c.action, target: c.target }
}

/// Expected points per second, written by hand before any training.
fn manual(w: &World, i: usize, c: &Cand, passes: bool) -> f64 {
    let side = i / 3;
    let hw = w.hw[i];
    let load = w.bots[i].load.len() as f64;
    let left = w.left();
    let (lit, change) = (w.active(side), until_change(side, w.winner, w.t));
    let crowd = (1. - 0.45 * c.partner * 2.).max(0.1) * (1. - 0.1 * c.rival * 2.);
    let keep = if c.same { 1.15 } else { 1. };
    // Home trip and unloading after a collection.
    let home = {
        let x = (c.x[18] + 1.) / 2. * W;
        ((x - 3.).max(0.) / hw.speed) + if x > LINE { 1. } else { 0.3 }
    };
    let value = match c.action {
        CLIMB => {
            if w.auto() {
                return -1.;
            }
            let started = !matches!(w.bots[i].tower, Tower::Off | Tower::Leaving { .. });
            let need = c.travel + c.work + if hw.climb_ok < 0.95 { 3. } else { 1. };
            // Go at the last safe moment, to the best level that still fits.
            if started && c.same {
                return 1e3 + 40.;
            }
            if left > need + 1. || left < c.travel + c.work + 0.2 || started {
                return -1.;
            }
            return 1e3 + c.qty;
        }
        SCORE => c.win * load * hw.hit / (c.travel + c.work + if load < 0.5 * hw.hopper as f64 { 3. } else { 0.5 }) * if c.same { 1.6 } else { 1. },
        STAGE => {
            if lit || load < 0.6 * hw.hopper as f64 {
                0.
            } else {
                load * hw.hit / (change.max(c.travel) + load / hw.shoot + 2.)
            }
        }
        SWEEP_SCORE => c.win * (c.qty * hw.hit * if hw.turret { 0.93 } else { 0.75 }) / (c.travel + c.work + 1.),
        COLLECT => {
            let get = c.qty + load;
            let total = c.travel + c.work + home + get / hw.shoot + 1.;
            let win = w.window(side, w.t + c.travel + c.work + home, w.t + total);
            // Without a lit hub at the end the load waits.
            let wait = if win > 0. { 0. } else { (change - total).max(0.) };
            if left < total { 0.05 } else { get * hw.hit * win.max(0.6) / (total + 0.5 * wait) * (c.qty / (0.3 * hw.hopper as f64)).min(1.) }
        }
        OUTPOST => c.qty * hw.hit / (c.travel + c.work + 3.) * 0.8,
        SWEEP_PASS if passes && !lit && change > c.travel + 3. => 0.62 * c.qty / (c.travel + c.work + 1.),
        PASS if passes && !lit && change > 3. && rel(side, w.bots[i].b.p).x > BACK => 0.5 * load / (c.travel + c.work + 2.),
        THROW => if lit { 1. } else { -1. },
        KEEP => 0.,
        _ => -1.,
    };
    value * crowd * keep
}
