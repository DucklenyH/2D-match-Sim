//! Joint three-robot alliance coach per DRIVE-COACH.md.
//!
//! Binds a nonlinear `Policy` with `2 * ACTIONS` rows of width `coach::WIDTH`:
//! - Rows `0..ACTIONS` score individual robot instructions using `coach::inputs`.
//! - Rows `ACTIONS..2*ACTIONS` score ordered directed interactions `(i, a) <- (j, b)`
//!   whose inputs start with a one-hot encoding of partner `j`'s proposed action kind,
//!   followed by observable geometry, timing, relative hardware, and team context.
//!
//! Team value of a joint assignment `a = [a0, a1, a2]`:
//! ```text
//! value(a) = sum_i score(kind_i, x_i)
//!          + sum_{i != j} score(ACTIONS + kind_i, pair(i, a_i, j, a_j))
//! ```
//! All features are public-only (never opponent jobs/goals, true `form`, or unresolved
//! AUTO shift winner), normalized to `[-1, 1]`, and 180-degree rotation invariant.
//! No feature identifies a preferred role or strategy name.
use crate::coach::{self, APART, Habits, KEEPS, WIDTH, bit, goes, safe_window, unit};
use crate::decide::{self, Cand, Loose};
use crate::field::*;
use crate::world::*;
use sim_core::{Random, V, discovery::{PairRow, Policy, Start, WIDE, Wide}};

/// Number of rows in a full joint coach policy (`0..ACTIONS` individual, `ACTIONS..2*ACTIONS` pairs).
pub const POLICY_ROWS: usize = 2 * ACTIONS;
/// Rows that score CLIMB itself: alone, and as the job of the first robot of a pair.
pub const CLIMB_ROWS: [usize; 2] = [CLIMB as usize, ACTIONS + CLIMB as usize];
/// Rows that score holding the rival zone, alone and in a pair, after all others. A policy without them never does it.
pub const ZONE_ROWS: [usize; 2] = [POLICY_ROWS, POLICY_ROWS + 1];
/// Version identifier for the pair-relation input layout (width `coach::WIDTH`).
pub const PAIR_LAYOUT_VERSION: u32 = 1;
/// Soft per-robot shortlist size used by bounded joint search during live play and training.
pub const SHORTLIST_LIMIT: usize = 12;

/// Feature indices inside the pair-interaction input vector (`0..ACTIONS` is partner one-hot).
pub mod pf {
    use crate::world::ACTIONS;
    pub const SAME_JOB_TARGET: usize = ACTIONS;
    pub const DEST_DIST: usize = ACTIONS + 1;
    pub const DEST_OVERLAP: usize = ACTIONS + 2;
    pub const DEST_NEAR: usize = ACTIONS + 3;
    pub const ARRIVAL_CLASH: usize = ACTIONS + 4;
    pub const TRAVEL_DIFF: usize = ACTIONS + 5;
    pub const FINISH_DIFF: usize = ACTIONS + 6;
    pub const WINDOW_OVERLAP: usize = ACTIONS + 7;
    pub const SEQ_GAP: usize = ACTIONS + 8;
    pub const BOT_DIST: usize = ACTIONS + 9;
    pub const I_DEST_TO_J_POS: usize = ACTIONS + 10;
    pub const J_DEST_TO_I_POS: usize = ACTIONS + 11;
    pub const DX_DEST: usize = ACTIONS + 12;
    pub const DY_DEST: usize = ACTIONS + 13;
    pub const I_SAME: usize = ACTIONS + 14;
    pub const J_SAME: usize = ACTIONS + 15;
    pub const I_QTY: usize = ACTIONS + 16;
    pub const J_QTY: usize = ACTIONS + 17;
    pub const I_LOAD_FRAC: usize = ACTIONS + 18;
    pub const J_LOAD_FRAC: usize = ACTIONS + 19;
    pub const SPEED_DIFF: usize = ACTIONS + 20;
    pub const SHOOT_DIFF: usize = ACTIONS + 21;
    pub const HOPPER_DIFF: usize = ACTIONS + 22;
    pub const CLIMB_DIFF: usize = ACTIONS + 23;
    pub const I_TALL: usize = ACTIONS + 24;
    pub const J_TALL: usize = ACTIONS + 25;
    pub const I_TURRET: usize = ACTIONS + 26;
    pub const J_TURRET: usize = ACTIONS + 27;
    pub const I_TRAVEL: usize = ACTIONS + 28;
    pub const J_TRAVEL: usize = ACTIONS + 29;
    pub const I_HUB_WIN: usize = ACTIONS + 30;
    pub const J_HUB_WIN: usize = ACTIONS + 31;
    pub const ZONE_STOCK_OWN: usize = ACTIONS + 32;
    pub const ZONE_STOCK_FOE: usize = ACTIONS + 33;
    pub const MIDDLE_STOCK: usize = ACTIONS + 34;
    pub const AUTO_FLAG: usize = ACTIONS + 35;
    pub const TIME_LEFT: usize = ACTIONS + 36;
    pub const ENDGAME: usize = ACTIONS + 37;
    pub const FOE_HUB_ACTIVE: usize = ACTIONS + 38;
    pub const OWN_HUB_ACTIVE: usize = ACTIONS + 39;
    pub const SCORE_DIFF: usize = ACTIONS + 40;
    pub const CHUTE_OWN: usize = ACTIONS + 41;
    pub const CHUTE_FOE: usize = ACTIONS + 42;
    pub const COUNT: usize = ACTIONS + 43;
}

const _: () = assert!(pf::COUNT == WIDTH);

/// Result of a joint search, retaining original indices into each actor's candidate list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Assignment {
    pub choices: [usize; 3],
    pub value: f64,
}

/// Untrained starting policy for a full joint coach (`2 * ACTIONS` rows x `WIDTH` features).
/// `hold` initializes continuation preference on individual rows `0..=OUTPOST`.
/// `space` initializes arrival-clash avoidance on pair rows `ACTIONS..=ACTIONS+OUTPOST`
/// (split `0.5` per directed pair so both directions sum to `-space`).
/// With `Habits::default()` this equals `Policy::new(POLICY_ROWS, WIDTH)`.
pub fn founder(h: Habits) -> Policy {
    let stride = 3 * WIDTH + 5;
    let mut weights = vec![0.; POLICY_ROWS * stride];
    for act in 0..=OUTPOST as usize {
        weights[act * stride + 1 + KEEPS] = h.hold;
        weights[(ACTIONS + act) * stride + 1 + pf::ARRIVAL_CLASH] = -0.5 * h.space;
    }
    serde_json::from_value(serde_json::json!({
        "actions": POLICY_ROWS,
        "features": WIDTH,
        "weights": weights,
    }))
    .unwrap()
}

/// Untrained starting policy for the retrained no-pairs control (`ACTIONS` rows x `WIDTH` features).
/// Train with `EsConfig { skipped_rows: ACTIONS, .. }` to keep the ES RNG stream aligned with `founder`.
pub fn founder_no_pairs(h: Habits) -> Policy {
    coach::founder(h)
}

fn is_zone(c: &Cand) -> bool {
    c.action == MARK && c.target == ZONE
}
/// The rows that score a job, alone and in a pair. For a partner, holding the zone looks like marking.
fn rows(action: u8, target: u8) -> [usize; 2] {
    if action == MARK && target == ZONE { ZONE_ROWS } else { [action as usize, ACTIONS + action as usize] }
}
pub fn has_zone_rows(p: &Policy) -> bool {
    p.weights().len() == (POLICY_ROWS + 2) * (3 * WIDTH + 5)
}
/// Starting weights of holding the zone: its value, what going on with it adds, what a dark own hub adds and a lit one
/// takes away, and the same for a slow shooter and a fast one.
pub type ZoneStart = [f64; 4];
/// "VALUE/HOLD/DARK/WEAK".
pub fn zone_values(s: &str) -> ZoneStart {
    let v: Vec<f64> = s.split('/').map(|x| x.parse().expect("number")).collect();
    let v: ZoneStart = v.try_into().expect("VALUE/HOLD/DARK/WEAK");
    assert!(v.iter().all(|v: &f64| v.abs() <= 8.), "starts run from -8 to 8");
    v
}
/// A finished coach with rows for holding the zone.
pub fn with_zone_rows(p: &Policy, [value, hold, dark, weak]: ZoneStart) -> Policy {
    assert!(p.validate(POLICY_ROWS, WIDTH));
    let mut weights = p.weights().to_vec();
    let mut row = [0.; 1 + KEEPS + 1];
    // Inputs of `decide::view`: 1 own hub lit, 9 own shooter.
    (row[0], row[1 + KEEPS], row[1 + 1], row[1 + 9]) = (value, hold, -dark, -weak);
    weights.extend(row);
    weights.resize((POLICY_ROWS + 2) * (3 * WIDTH + 5), 0.);
    serde_json::from_value(serde_json::json!({"actions": POLICY_ROWS + 2, "features": WIDTH, "weights": weights})).unwrap()
}

/// Public match/team slice and per-robot static facts cached once per alliance decision.
struct PairContext {
    side: usize,
    pos: [V; 3],
    load_frac: [f64; 3],
    speed: [f64; 3],
    shoot: [f64; 3],
    hopper: [f64; 3],
    climb_ok: [f64; 3],
    tall: [f64; 3],
    turret: [f64; 3],
    team: [f64; 11],
}

impl PairContext {
    fn new(w: &World, side: usize, loose: &Loose) -> Self {
        let foe = 1 - side;
        let (chute, middle) = (loose.chute.map(|n| n as f64), loose.middle as f64);
        let left = if w.auto() { w.left() / 20. } else { w.left() / 140. } * 2. - 1.;
        let endgame = if w.auto() { 0. } else { 1. - (w.left() / 30.).min(1.) };
        let team = [
            w.zone_stock[side] as f64 / 200.,
            w.zone_stock[foe] as f64 / 200.,
            middle / 300.,
            if w.auto() { 1. } else { -1. },
            left,
            endgame,
            if w.active(foe) { 1. } else { -1. },
            if w.active(side) { 1. } else { -1. },
            (w.score[side] - w.score[foe]) as f64 / 300.,
            chute[side] / 24.,
            chute[foe] / 24.,
        ]
        .map(unit);
        let pos = std::array::from_fn(|k| w.bots[side * 3 + k].b.p);
        let load_frac = std::array::from_fn(|k| {
            let i = side * 3 + k;
            unit(w.bots[i].load.len() as f64 / w.hw[i].hopper as f64 * 2. - 1.)
        });
        let speed = std::array::from_fn(|k| w.hw[side * 3 + k].speed);
        let shoot = std::array::from_fn(|k| w.hw[side * 3 + k].shoot);
        let hopper = std::array::from_fn(|k| w.hw[side * 3 + k].hopper as f64);
        let climb_ok = std::array::from_fn(|k| w.hw[side * 3 + k].climb_ok);
        let tall = std::array::from_fn(|k| bit(w.hw[side * 3 + k].tall));
        let turret = std::array::from_fn(|k| bit(w.hw[side * 3 + k].turret));
        Self { side, pos, load_frac, speed, shoot, hopper, climb_ok, tall, turret, team }
    }

    #[inline]
    fn fill(
        &self,
        i: usize,
        a: &Meta,
        j: usize,
        b: &Meta,
        x: &mut [f64; WIDTH],
    ) {
        x.fill(0.);
        x[b.action as usize] = 1.;
        let d_dest = a.dest.dist(b.dest);
        let overlap = d_dest < 2. * R;
        let clash = if goes(a.action) && goes(b.action) && overlap {
            (1. - (a.travel - b.travel).abs() / APART).max(0.)
        } else {
            0.
        };
        let (a_end, b_end) = (a.travel + a.work, b.travel + b.work);
        let win_ov = (a_end.min(b_end) - a.travel.max(b.travel)).max(0.);
        let rel_a = rel(self.side, a.dest);
        let rel_b = rel(self.side, b.dest);
        x[pf::SAME_JOB_TARGET] = bit(a.action == b.action && a.target == b.target);
        x[pf::DEST_DIST] = unit(d_dest / 10. * 2. - 1.);
        x[pf::DEST_OVERLAP] = bit(overlap);
        x[pf::DEST_NEAR] = bit(d_dest < 1.8);
        x[pf::ARRIVAL_CLASH] = clash;
        x[pf::TRAVEL_DIFF] = unit((a.travel - b.travel) / 6.);
        x[pf::FINISH_DIFF] = unit((a_end - b_end) / 8.);
        x[pf::WINDOW_OVERLAP] = unit(win_ov / 6.);
        x[pf::SEQ_GAP] = unit((b.travel - a_end) / 6.);
        x[pf::BOT_DIST] = unit(self.pos[i].dist(self.pos[j]) / 10. * 2. - 1.);
        x[pf::I_DEST_TO_J_POS] = unit(a.dest.dist(self.pos[j]) / 10. * 2. - 1.);
        x[pf::J_DEST_TO_I_POS] = unit(b.dest.dist(self.pos[i]) / 10. * 2. - 1.);
        x[pf::DX_DEST] = unit((rel_a.x - rel_b.x) / W);
        x[pf::DY_DEST] = unit((rel_a.y - rel_b.y) / H);
        x[pf::I_SAME] = bit(a.same);
        x[pf::J_SAME] = bit(b.same);
        x[pf::I_QTY] = unit(a.qty / 30.);
        x[pf::J_QTY] = unit(b.qty / 30.);
        x[pf::I_LOAD_FRAC] = self.load_frac[i];
        x[pf::J_LOAD_FRAC] = self.load_frac[j];
        x[pf::SPEED_DIFF] = unit((self.speed[i] - self.speed[j]) / 2.);
        x[pf::SHOOT_DIFF] = unit((self.shoot[i] - self.shoot[j]) / 6.);
        x[pf::HOPPER_DIFF] = unit((self.hopper[i] - self.hopper[j]) / 30.);
        x[pf::CLIMB_DIFF] = unit(self.climb_ok[i] - self.climb_ok[j]);
        x[pf::I_TALL] = self.tall[i];
        x[pf::J_TALL] = self.tall[j];
        x[pf::I_TURRET] = self.turret[i];
        x[pf::J_TURRET] = self.turret[j];
        x[pf::I_TRAVEL] = unit(a.travel / 6.);
        x[pf::J_TRAVEL] = unit(b.travel / 6.);
        x[pf::I_HUB_WIN] = a.win;
        x[pf::J_HUB_WIN] = b.win;
        x[pf::ZONE_STOCK_OWN..WIDTH].copy_from_slice(&self.team);
    }
}

#[derive(Clone, Copy)]
struct Meta {
    action: u8,
    target: u8,
    dest: V,
    travel: f64,
    work: f64,
    qty: f64,
    same: bool,
    win: f64,
}

impl Meta {
    fn zone(&self) -> bool {
        self.action == MARK && self.target == ZONE
    }
    fn from_cand(w: &World, c: &Cand) -> Self {
        Self {
            action: c.action,
            target: c.target,
            dest: c.at,
            travel: c.travel,
            work: c.work,
            qty: c.qty,
            same: c.same,
            win: safe_window(w, c),
        }
    }
}

/// Input groups of eight that differ from pair to pair: inputs 8 to 47.
const GROUPS: usize = 5;
/// Place of a pair input in them.
const fn slot(k: usize) -> usize {
    k - 8
}
/// Proposals of one robot by column, four to a block. A last block that is not full repeats its first proposal.
struct Block {
    job: [usize; WIDE],
    target: [u8; WIDE],
    goes: [bool; WIDE],
    dest: [Wide; 2],
    /// The destination in the alliance's own view.
    rel: [Wide; 2],
    travel: Wide,
    end: Wide,
    same: Wide,
    qty: Wide,
    long: Wide,
    win: Wide,
}
impl Block {
    fn of(side: usize, list: &[Meta]) -> Vec<Self> {
        list.chunks(WIDE).map(|m| {
            let m: [&Meta; WIDE] = std::array::from_fn(|n| m.get(n).unwrap_or(&m[0]));
            let rel = m.map(|m| rel(side, m.dest));
            Block {
                job: m.map(|m| m.action as usize),
                target: m.map(|m| m.target),
                goes: m.map(|m| goes(m.action)),
                dest: [m.map(|m| m.dest.x), m.map(|m| m.dest.y)],
                rel: [rel.map(|p| p.x), rel.map(|p| p.y)],
                travel: m.map(|m| m.travel),
                end: m.map(|m| m.travel + m.work),
                same: m.map(|m| bit(m.same)),
                qty: m.map(|m| unit(m.qty / 30.)),
                long: m.map(|m| unit(m.travel / 6.)),
                win: m.map(|m| m.win),
            }
        }).collect()
    }
}
fn each(f: impl FnMut(usize) -> f64) -> Wide {
    std::array::from_fn(f)
}
impl PairContext {
    /// One per job, and one for holding the zone if the policy has it.
    fn rows<'p>(&self, p: &'p Policy) -> Vec<PairRow<'p, GROUPS>> {
        let zone = has_zone_rows(p).then_some(ZONE_ROWS[1]);
        (ACTIONS..POLICY_ROWS).chain(zone).map(|k| p.pair_row(k, &self.team[3..])).collect()
    }
    /// What each proposal of robot `i` (rows) gains from each one of robot `j` (columns, padded to whole blocks). The
    /// inputs are those of `fill`.
    fn gains(&self, rows: &[PairRow<GROUPS>], i: usize, a: &[Meta], j: usize, b: &[Block]) -> Vec<Wide> {
        let apart = |p: V, d: &Block| each(|n| { let (x, y) = (p.x - d.dest[0][n], p.y - d.dest[1][n]); (x * x + y * y).sqrt() });
        // Inputs that do not depend on the proposal of `i`.
        let mut fixed = [0.; WIDTH];
        fixed[pf::BOT_DIST] = unit(self.pos[i].dist(self.pos[j]) / 10. * 2. - 1.);
        fixed[pf::I_LOAD_FRAC] = self.load_frac[i];
        fixed[pf::J_LOAD_FRAC] = self.load_frac[j];
        fixed[pf::SPEED_DIFF] = unit((self.speed[i] - self.speed[j]) / 2.);
        fixed[pf::SHOOT_DIFF] = unit((self.shoot[i] - self.shoot[j]) / 6.);
        fixed[pf::HOPPER_DIFF] = unit((self.hopper[i] - self.hopper[j]) / 30.);
        fixed[pf::CLIMB_DIFF] = unit(self.climb_ok[i] - self.climb_ok[j]);
        fixed[pf::I_TALL] = self.tall[i];
        fixed[pf::J_TALL] = self.tall[j];
        fixed[pf::I_TURRET] = self.turret[i];
        fixed[pf::J_TURRET] = self.turret[j];
        fixed[pf::ZONE_STOCK_OWN..WIDTH].copy_from_slice(&self.team);
        let mut sets: Vec<[[Wide; 8]; GROUPS]> = b.iter().map(|d| {
            let mut x = [[[0.; WIDE]; 8]; GROUPS];
            let flat = x.as_flattened_mut();
            for (k, v) in flat.iter_mut().enumerate() { *v = [fixed[k + 8]; WIDE] }
            flat[slot(pf::J_DEST_TO_I_POS)] = apart(self.pos[i], d).map(|d| unit(d / 10. * 2. - 1.));
            flat[slot(pf::J_SAME)] = d.same;
            flat[slot(pf::J_QTY)] = d.qty;
            flat[slot(pf::J_TRAVEL)] = d.long;
            flat[slot(pf::J_HUB_WIN)] = d.win;
            x
        }).collect();
        let mut starts: Vec<Start> = vec![[[[0.; WIDE]; 8]; 3]; b.len()];
        let mut last = usize::MAX;
        let mut out = Vec::with_capacity(a.len() * b.len());
        for m in a {
            let job = m.action as usize;
            let at_row = if m.zone() { ACTIONS } else { job };
            let row = &rows[at_row];
            if at_row != last {
                last = at_row;
                starts.iter_mut().zip(b).for_each(|(start, d)| row.start(&d.job, start))
            }
            let (travel, end, moves, at) = (m.travel, m.travel + m.work, goes(m.action), rel(self.side, m.dest));
            let mine = [
                (pf::I_DEST_TO_J_POS, unit(m.dest.dist(self.pos[j]) / 10. * 2. - 1.)),
                (pf::I_SAME, bit(m.same)),
                (pf::I_QTY, unit(m.qty / 30.)),
                (pf::I_TRAVEL, unit(travel / 6.)),
                (pf::I_HUB_WIN, m.win),
            ];
            for ((d, x), start) in b.iter().zip(&mut sets).zip(&starts) {
                let far = apart(m.dest, d);
                let overlap = far.map(|d| d < 2. * R);
                let flat = x.as_flattened_mut();
                let mut set = |k: usize, v: Wide| flat[slot(k)] = v;
                set(pf::SAME_JOB_TARGET, each(|n| bit(job == d.job[n] && m.target == d.target[n])));
                set(pf::DEST_DIST, far.map(|d| unit(d / 10. * 2. - 1.)));
                set(pf::DEST_OVERLAP, overlap.map(bit));
                set(pf::DEST_NEAR, far.map(|d| bit(d < 1.8)));
                set(pf::ARRIVAL_CLASH, if !moves || !overlap.contains(&true) { [0.; WIDE] } else {
                    each(|n| if d.goes[n] && overlap[n] { (1. - (travel - d.travel[n]).abs() / APART).max(0.) } else { 0. })
                });
                set(pf::TRAVEL_DIFF, each(|n| unit((travel - d.travel[n]) / 6.)));
                set(pf::FINISH_DIFF, each(|n| unit((end - d.end[n]) / 8.)));
                set(pf::WINDOW_OVERLAP, each(|n| unit((end.min(d.end[n]) - travel.max(d.travel[n])).max(0.) / 6.)));
                set(pf::SEQ_GAP, each(|n| unit((d.travel[n] - end) / 6.)));
                set(pf::DX_DEST, each(|n| unit((at.x - d.rel[0][n]) / W)));
                set(pf::DY_DEST, each(|n| unit((at.y - d.rel[1][n]) / H)));
                for (k, v) in mine { set(k, [v; WIDE]) }
                out.push(row.score(start, x))
            }
        }
        out
    }
    /// Both directed values together, for every proposal of robot `i` (rows) with every one of robot `j`.
    fn table(&self, rows: &[PairRow<GROUPS>], i: usize, a: &[Meta], j: usize, b: &[Meta]) -> Vec<f64> {
        let (ba, bb) = (Block::of(self.side, a), Block::of(self.side, b));
        let (mine, yours) = (self.gains(rows, i, a, j, &bb), self.gains(rows, j, b, i, &ba));
        let (mine, yours) = (mine.as_flattened(), yours.as_flattened());
        let (across, down) = (WIDE * bb.len(), WIDE * ba.len());
        let mut out = Vec::with_capacity(a.len() * b.len());
        for k in 0..a.len() {
            out.extend((0..b.len()).map(|n| mine[k * across + n] + yours[n * down + k]))
        }
        out
    }
}

/// Directed pair-interaction input vector for `(bot_i, a)` observing proposed `(bot_j, b)`
/// on the same alliance. Primarily for inspection and tests.
pub fn pair_inputs(w: &World, bot_i: usize, a: &Cand, bot_j: usize, b: &Cand) -> [f64; WIDTH] {
    let side = bot_i / 3;
    assert_eq!(side, bot_j / 3, "pair_inputs requires teammates");
    let ctx = PairContext::new(w, side, &Loose::count(w));
    let ma = Meta::from_cand(w, a);
    let mb = Meta::from_cand(w, b);
    let mut x = [0.; WIDTH];
    ctx.fill(bot_i % 3, &ma, bot_j % 3, &mb, &mut x);
    x
}

/// Joint legality predicate across the three alliance robots (G419: no pair may close
/// matching passages 0+3 or 1+2 simultaneously).
pub fn joint_allowed(choices: [Choice; 3]) -> bool {
    for a in 0..3 {
        for b in a + 1..3 {
            if choices[a].action == BLOCK
                && choices[b].action == BLOCK
                && choices[a].target + choices[b].target == 3
            {
                return false;
            }
        }
    }
    true
}

/// Singleton continuation candidate for a noninterruptible actor (e.g. `Tower::Leaving`).
pub fn continuation_candidate(w: &World, i: usize) -> Cand {
    let c = w.bots[i].choice;
    let travel = match w.bots[i].tower {
        Tower::Leaving { until } => (until - w.t).max(0.),
        _ => 0.,
    };
    let mut cand = decide::fallback_cand(w, i, c, travel, 0.);
    cand.same = true;
    cand
}

/// Legal candidates for robot `i` inside a simultaneous three-robot joint decision.
/// Noninterruptible actors (`Tower::Leaving`) receive a singleton continuation.
/// Interruptible actors receive `decide::candidates` plus any `BLOCK` target that was
/// only hidden because a partner previously held the matching passage (G419 is enforced
/// across proposed assignments jointly by `joint_allowed`).
pub fn joint_candidates(w: &World, i: usize) -> Vec<Cand> {
    joint_candidates_with(w, i, &Loose::count(w))
}
fn joint_candidates_with(w: &World, i: usize, loose: &Loose) -> Vec<Cand> {
    if matches!(w.bots[i].tower, Tower::Leaving { .. }) {
        return vec![continuation_candidate(w, i)];
    }
    let mut list = decide::candidates_with(w, i, loose);
    decide::add_joint_blocks(w, i, &mut list);
    list
}

/// What a joint coach chooses from. Holding the zone is offered in TELEOP, where the game and the policy have it.
pub fn joint_lists(w: &World, side: usize, p: &Policy) -> [Vec<Cand>; 3] {
    let loose = Loose::count(w);
    std::array::from_fn(|k| {
        let i = side * 3 + k;
        let mut list = joint_candidates_with(w, i, &loose);
        if w.physics.zone_job && has_zone_rows(p) && !w.auto() && !matches!(w.bots[i].tower, Tower::Leaving { .. }) {
            list.push(decide::zone_cand(w, i));
        }
        list
    })
}

/// Which robots on `side` are due to reconsider now (excluding noninterruptible `Leaving` robots).
pub fn due_mask(w: &World, side: usize) -> [bool; 3] {
    std::array::from_fn(|k| {
        let b = &w.bots[side * 3 + k];
        !matches!(b.tower, Tower::Leaving { .. }) && (b.done || w.t >= b.decide - 1e-9)
    })
}

/// Bounded / exact joint selector matching `DRIVE-COACH.md` and `rust/drive-coach/src/lib.rs`:
/// - `limit == usize::MAX` runs exact enumeration.
/// - Finite `limit` retains the continuation candidate (or a seeded random candidate if none),
///   the best individual candidate of each action kind, and highest-scoring extras up to the
///   soft `limit`, retrying full exact enumeration if no retained combination is legal.
/// - Ties use independent uniform reservoir draws from `rng` (never referee randomness).
/// - Returns original indices into `lists[0]`, `lists[1]`, `lists[2]`.
pub fn assign_joint(
    w: &World,
    side: usize,
    lists: &[Vec<Cand>; 3],
    p: &Policy,
    use_pairs: bool,
    limit: usize,
    rng: &mut Random,
) -> Option<Assignment> {
    assert!(limit > 0);
    if use_pairs {
        assert!(p.fits(POLICY_ROWS, WIDTH) || p.fits(POLICY_ROWS + 2, WIDTH), "joint policy with pairs must have 2*ACTIONS rows x WIDTH features");
    } else {
        assert!(
            p.fits(ACTIONS, WIDTH) || p.fits(POLICY_ROWS, WIDTH) || p.fits(POLICY_ROWS + 2, WIDTH),
            "joint policy without pairs must have ACTIONS or 2*ACTIONS rows x WIDTH features"
        );
    }
    if lists.iter().any(Vec::is_empty) {
        return None;
    }

    let loose = Loose::count(w);
    let own: [Vec<f64>; 3] = std::array::from_fn(|k| {
        let bot = side * 3 + k;
        coach::inputs_with(w, bot, &lists[k], &loose)
            .zip(&lists[k])
            .map(|(x, c)| {
                let v = p.score_lanes(rows(c.action, c.target)[0], &x);
                debug_assert!(v.is_finite());
                v
            })
            .collect()
    });
    let ctx = if use_pairs { Some(PairContext::new(w, side, &loose)) } else { None };
    assign_with_precomputed(w, lists, &own, ctx.as_ref(), p, limit, rng)
}

/// Original indices that the bounded search keeps for one robot, given each option's own value. Holding the zone is the
/// last option and is always kept, outside the limit and without a random number, so that offering it changes nothing else.
pub(crate) fn shortlist(list: &[Cand], own: &[f64], limit: usize, rng: &mut Random) -> Vec<usize> {
    if let [rest @ .., last] = list
        && !rest.is_empty()
        && is_zone(last)
    {
        let mut kept = shortlist(rest, own, limit, rng);
        kept.push(rest.len());
        return kept;
    }
    if list.len() <= limit {
        return (0..list.len()).collect();
    }
    // Reserve continuation if present; otherwise pick a seeded random candidate first
    // so neutral founders do not bias toward the first target in the map.
    let first = list.iter().position(|c| c.same).unwrap_or_else(|| rng.index(list.len()));
    let draws: Vec<f64> = list.iter().map(|_| rng.draw()).collect();
    let order = ranking(own, &draws);
    let mut selected = vec![false; list.len()];
    let mut represented = [false; ACTIONS];
    selected[first] = true;
    for &a in &order {
        let kind = list[a].action as usize;
        if !represented[kind] {
            selected[a] = true;
            represented[kind] = true;
        }
    }
    let mut count = selected.iter().filter(|&&v| v).count();
    for a in order {
        if count >= limit {
            break;
        }
        if !selected[a] {
            selected[a] = true;
            count += 1;
        }
    }
    (0..list.len()).filter(|&a| selected[a]).collect()
}

/// Indices from the best own value down, equal ones by draw.
fn ranking(own: &[f64], draws: &[f64]) -> Vec<usize> {
    // One whole number per option, much faster to sort: the value with its order reversed (as in `f64::total_cmp`),
    // the draw, which is a multiple of 2^-32, and the index.
    let mut keys: Vec<u128> = own.iter().zip(draws).enumerate().map(|(a, (v, u))| {
        let bits = v.to_bits() as i64;
        let up = (bits ^ ((bits >> 63) as u64 >> 1) as i64) as u64 ^ 1 << 63;
        (!up as u128) << 64 | ((u * 4294967296.) as u128) << 32 | a as u128
    }).collect();
    keys.sort_unstable();
    if keys.windows(2).all(|k| k[0] >> 32 != k[1] >> 32) {
        return keys.iter().map(|&k| k as u32 as usize).collect();
    }
    // Equal value and draw: keep the order that this sort has always given, so that old runs can be repeated.
    let mut order: Vec<(usize, f64)> = draws.iter().copied().enumerate().collect();
    order.sort_unstable_by(|&(a, u), &(b, v)| own[b].total_cmp(&own[a]).then_with(|| u.total_cmp(&v)));
    order.into_iter().map(|o| o.0).collect()
}

fn assign_with_precomputed(
    w: &World,
    lists: &[Vec<Cand>; 3],
    own: &[Vec<f64>; 3],
    ctx: Option<&PairContext>,
    p: &Policy,
    limit: usize,
    rng: &mut Random,
) -> Option<Assignment> {
    // Select retained original indices per robot.
    let kept: [Vec<usize>; 3] = std::array::from_fn(|k| shortlist(&lists[k], &own[k], limit, rng));
    let (n0, n2) = (kept[0].len(), kept[2].len());

    // Both directed pair scores for each unordered pair (1,0), (0,2), (1,2), the last two with a row per choice of robot 2.
    let tables = ctx.map(|ctx| {
        let meta: [Vec<Meta>; 3] = std::array::from_fn(|k| kept[k].iter().map(|&a| Meta::from_cand(w, &lists[k][a])).collect());
        let rows = ctx.rows(p);
        [(1, 0), (0, 2), (1, 2)].map(|(i, j)| ctx.table(&rows, i, &meta[i], j, &meta[j]))
    });
    // G419: two robots may not close matching passages.
    let shut = |k: usize, a: usize, n: usize, b: usize| {
        let (c, d) = (&lists[k][a], &lists[n][b]);
        c.action == BLOCK && d.action == BLOCK && c.target + d.target == 3
    };

    let own2: Vec<f64> = kept[2].iter().map(|&a| own[2][a]).collect();
    // Values of all choices of robot 2 for given ones of the others.
    let mut line = vec![0.; n2];
    let mut best: Option<Assignment> = None;
    let mut top = f64::NEG_INFINITY;
    let mut tied = 0_u64;
    for (o0, &i0) in kept[0].iter().enumerate() {
        for (o1, &i1) in kept[1].iter().enumerate() {
            if shut(0, i0, 1, i1) {
                continue;
            }
            let v01 = own[0][i0] + own[1][i1] + tables.as_ref().map_or(0., |t| t[0][o1 * n0 + o0]);
            if let Some([_, t02, t12]) = &tables {
                let (a, b) = (&t02[o0 * n2..][..n2], &t12[o1 * n2..][..n2]);
                for k in 0..n2 { line[k] = v01 + own2[k] + (a[k] + b[k]) }
            } else {
                for k in 0..n2 { line[k] = v01 + own2[k] + 0. }
            }
            if !line.iter().fold(false, |hit, &v| hit | (v >= top)) {
                continue;
            }
            for (&value, &i2) in line.iter().zip(&kept[2]) {
                debug_assert!(value.is_finite());
                if value < top || shut(0, i0, 2, i2) || shut(1, i1, 2, i2) {
                    continue;
                }
                if value > top {
                    top = value;
                    tied = 0;
                }
                tied += 1;
                if tied == 1 || rng.draw() < 1. / tied as f64 {
                    best = Some(Assignment { choices: [i0, i1, i2], value });
                }
            }
        }
    }

    if best.is_none() && lists.iter().any(|l| l.len() > limit) {
        return assign_with_precomputed(w, lists, own, ctx, p, usize::MAX, rng);
    }
    best
}

/// Choose joint commands for all three robots given explicit candidate lists.
pub fn choose_joint(
    w: &World,
    side: usize,
    lists: &[Vec<Cand>; 3],
    p: &Policy,
    use_pairs: bool,
    limit: usize,
    rng: &mut Random,
) -> Option<([Choice; 3], Assignment)> {
    let assign = assign_joint(w, side, lists, p, use_pairs, limit, rng)?;
    let choices = std::array::from_fn(|k| {
        let c = &lists[k][assign.choices[k]];
        Choice { action: c.action, target: c.target }
    });
    Some((choices, assign))
}

/// Hook for `world.rs`: returns `Some([Choice; 3])` when at least one robot on `side` is due
/// to reconsider; otherwise returns `None` without touching `rng`.
/// Noninterruptible (`Tower::Leaving`) robots keep their current choice as a singleton
/// continuation so partners can still coordinate around them.
pub fn joint_decision(
    w: &World,
    side: usize,
    p: &Policy,
    use_pairs: bool,
    rng: &mut Random,
) -> Option<[Choice; 3]> {
    if !due_mask(w, side).iter().any(|&d| d) {
        return None;
    }
    let lists = joint_lists(w, side, p);
    let found = choose_joint(w, side, &lists, p, use_pairs, SHORTLIST_LIMIT, rng);
    decide::recycle(lists);
    Some(found?.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decide::Brain;
    use crate::study::lineup;
    use sim_core::{v, discovery::{EsConfig, evolution_strategy}};
    use std::collections::BTreeSet;

    fn at(t: f64, seed: u32, brain: &Brain) -> World<'static> {
        let mut w = World::new(lineup(seed), seed, Physics::default());
        for k in 0..(t / DT).round() as usize {
            w.step(k, [brain, brain]);
        }
        w
    }

    fn neutral_joint() -> Policy {
        founder(Habits::default())
    }

    fn set_weight(p: &mut Policy, row: usize, col: usize, val: f64) {
        let mut j = serde_json::to_value(&*p).unwrap();
        let stride = 3 * WIDTH + 5;
        j["weights"][row * stride + col] = serde_json::json!(val);
        *p = serde_json::from_value(j).unwrap();
    }

    fn make_cand(w: &World, i: usize, action: u8, target: u8, travel: f64, work: f64, same: bool) -> Cand {
        let mut c = decide::fallback_cand(w, i, Choice { action, target }, travel, work);
        c.same = same;
        c.x[KEEPS] = if same { 1. } else { -1. };
        c
    }

    /// Empty rows that are offered but never win leave every match as it is. Rows with value do get used.
    #[test]
    fn zone_rows_change_nothing_until_they_have_value() {
        let p = founder(Habits { hold: 1., space: 1. });
        let on = Physics { zone_job: true, ..Physics::default() };
        let play = |p: Policy, physics: &Physics| {
            let (a, b) = (Brain::JointCoach { policy: p, pairs: true }, Brain::Manual { passes: true });
            let w = crate::world::play(lineup(631_001), 631_001, [&a, &b], physics, true);
            (serde_json::to_string(&serde_json::json!([w.score, w.stats, w.log, w.frames])).unwrap(), w.deeds[0].zone_seconds)
        };
        let plain = play(p.clone(), &Physics::default());
        assert!(!has_zone_rows(&p) && has_zone_rows(&with_zone_rows(&p, [0.; 4])));
        assert!(plain == play(p.clone(), &on), "a coach without the rows is offered nothing");
        assert!(plain == play(with_zone_rows(&p, [-8., 4., 0., 0.]), &on), "an idle offer changed the match");
        assert!(plain == play(with_zone_rows(&p, [8., 0., 0., 0.]), &Physics::default()), "the setting is off");
        assert!(play(with_zone_rows(&p, [8., 0., 0., 0.]), &on).1 > 300., "three robots hold the zone");
    }

    #[test]
    fn ranking_equals_the_plain_sort() {
        let mut r = Random(3);
        for n in 1..200 {
            // Few different values and draws in every other round, so that full ties occur as well.
            let few = |r: &mut Random| [-1.5, -0., 0., 2., f64::INFINITY, -1e-300][r.index(6)];
            let own: Vec<f64> = (0..n).map(|_| if n % 2 == 0 { few(&mut r) } else { r.draw() * 2. - 1. }).collect();
            let draws: Vec<f64> = (0..n).map(|_| if n % 4 == 0 { r.index(3) as f64 / 4. } else { r.draw() }).collect();
            let mut order: Vec<(usize, f64)> = draws.iter().copied().enumerate().collect();
            order.sort_unstable_by(|&(a, u), &(b, v)| own[b].total_cmp(&own[a]).then_with(|| u.total_cmp(&v)));
            assert_eq!(ranking(&own, &draws), order.iter().map(|o| o.0).collect::<Vec<_>>());
        }
    }

    /// The tables equal the plain sums of `score_lanes` over `pair_inputs`, bit for bit.
    #[test]
    fn tables_equal_the_plain_pair_values() {
        let mut r = Random(5);
        let mut j = serde_json::to_value(with_zone_rows(&neutral_joint(), [0.; 4])).unwrap();
        for x in j["weights"].as_array_mut().unwrap() { *x = (r.draw() * 2. - 1.).into() }
        let p: Policy = serde_json::from_value(j).unwrap();
        let brain = Brain::JointCoach { policy: p.clone(), pairs: true };
        let mut kinds = BTreeSet::new();
        for (t, seed) in [(0.1, 5), (12., 6), (40., 7), (90., 8), (140., 9)] {
            let w = at(t, seed, &brain);
            for side in 0..2 {
                let ctx = PairContext::new(&w, side, &Loose::count(&w));
                let rows = ctx.rows(&p);
                for (i, j) in [(0, 1), (2, 1), (2, 0)] {
                    // Every fifth, so that blocks mix jobs and end unfilled.
                    let [a, b] = [i, j].map(|k| joint_candidates(&w, side * 3 + k).into_iter().step_by(5).chain([decide::zone_cand(&w, side * 3 + k)]).collect::<Vec<_>>());
                    let meta = |l: &[Cand]| l.iter().map(|c| Meta::from_cand(&w, c)).collect::<Vec<_>>();
                    let mut table = ctx.table(&rows, i, &meta(&a), j, &meta(&b)).into_iter();
                    for c in &a {
                        for d in &b {
                            kinds.extend([c.action, d.action]);
                            let value = |i: usize, c: &Cand, j: usize, d: &Cand| p.score_lanes(super::rows(c.action, c.target)[1], &pair_inputs(&w, side * 3 + i, c, side * 3 + j, d));
                            assert_eq!(table.next().unwrap().to_bits(), (value(i, c, j, d) + value(j, d, i, c)).to_bits())
                        }
                    }
                }
            }
        }
        assert!(kinds.len() >= 8, "{kinds:?}")
    }

    #[test]
    fn founder_is_neutral_and_splits_pair_space_habit() {
        assert_eq!(founder(Habits::default()), Policy::new(POLICY_ROWS, WIDTH));
        assert_eq!(founder_no_pairs(Habits::default()), Policy::new(ACTIONS, WIDTH));
        let j = serde_json::to_value(founder(Habits { hold: 0.8, space: 0.6 })).unwrap();
        let mut vals: Vec<f64> = j["weights"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .filter(|x| *x != 0.)
            .collect();
        vals.sort_by(f64::total_cmp);
        assert_eq!(vals, [[-0.3; 10], [0.8; 10]].concat());
    }

    #[test]
    fn pair_terms_let_two_locally_worse_jobs_win_together() {
        let w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        let mut p = neutral_joint();
        // Individual: STAGE(0) beats PASS(0) and COLLECT(0) for every robot.
        set_weight(&mut p, STAGE as usize, 0, 1.0);
        set_weight(&mut p, PASS as usize, 0, 0.0);
        set_weight(&mut p, COLLECT as usize, 0, 0.0);
        // Pair interaction: PASS observing COLLECT gets +3.0 (total synergy beats +1.0 + +1.0).
        set_weight(&mut p, ACTIONS + PASS as usize, 1 + COLLECT as usize, 3.0);

        let lists: [Vec<Cand>; 3] = [
            vec![make_cand(&w, 0, STAGE, 0, 1., 1., false), make_cand(&w, 0, PASS, 0, 0., 1., false)],
            vec![make_cand(&w, 1, STAGE, 0, 1., 1., false), make_cand(&w, 1, COLLECT, 0, 1., 1., false)],
            vec![make_cand(&w, 2, STAGE, 1, 1., 1., false)],
        ];
        // With pair terms enabled, (PASS, COLLECT, STAGE) wins even though STAGE wins individually.
        let (with_pairs, a) = choose_joint(&w, 0, &lists, &p, true, usize::MAX, &mut Random(1)).unwrap();
        assert_eq!(a.choices, [1, 1, 0]);
        assert_eq!(with_pairs.map(|c| c.action), [PASS, COLLECT, STAGE]);
        assert!((a.value - 4.0).abs() < 1e-9);

        // With pair terms disabled (runtime ablation), individual scores pick (STAGE, STAGE, STAGE).
        let (no_pairs, b) = choose_joint(&w, 0, &lists, &p, false, usize::MAX, &mut Random(1)).unwrap();
        assert_eq!(b.choices, [0, 0, 0]);
        assert_eq!(no_pairs.map(|c| c.action), [STAGE, STAGE, STAGE]);
        assert!((b.value - 3.0).abs() < 1e-9);
    }

    #[test]
    fn joint_space_habit_avoids_proposed_clash_not_stale_job() {
        let mut w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        w.hw[1] = w.hw[0];
        w.bots[1].b.p = w.bots[0].b.p;
        // Partner 1's *previous* job was COLLECT(cell), which is stale once partner 1 proposes STAGE.
        let c_col = make_cand(&w, 0, COLLECT, 10, 0.5, 1., false);
        let c_col_1 = make_cand(&w, 1, COLLECT, 10, 0.5, 1., false);
        let c_stage_0 = make_cand(&w, 0, STAGE, 1, 2.0, 1., false);
        let c_stage_1 = make_cand(&w, 1, STAGE, 2, 2.0, 1., false);
        let c_stage_2 = make_cand(&w, 2, STAGE, 3, 2.0, 1., false);
        w.bots[1].choice = Choice { action: COLLECT, target: 10 };
        w.bots[1].done = false;
        let mut p = founder(Habits { hold: 0., space: 2. });
        set_weight(&mut p, COLLECT as usize, 0, 0.5);
        // Both bots have COLLECT(10) and STAGE; only one should take COLLECT(10).
        let lists = [vec![c_col, c_stage_0], vec![c_col_1, c_stage_1], vec![c_stage_2]];
        let (_, a) = choose_joint(&w, 0, &lists, &p, true, usize::MAX, &mut Random(5)).unwrap();
        assert_ne!((a.choices[0], a.choices[1]), (0, 0), "both robots clashed on COLLECT(10)");
        assert!(a.choices[0] == 0 || a.choices[1] == 0, "one robot should still take COLLECT(10)");
    }

    #[test]
    fn joint_block_enforces_g419_and_allows_simultaneous_swap() {
        let mut w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        for k in 0..3 {
            w.hw[k] = &crate::study::ROSTER[0];
        }
        // Make robot 0 previously hold BLOCK(1) and robot 1 hold STAGE (neither leaving the tower).
        for k in 0..3 {
            w.bots[k].tower = Tower::Off;
        }
        w.bots[0].choice = Choice { action: BLOCK, target: 1 };
        w.bots[1].choice = Choice { action: STAGE, target: 0 };
        w.bots[2].choice = Choice { action: STAGE, target: 1 };
        // Legacy decide::candidates omits BLOCK(2) for robot 1...
        assert!(!decide::candidates(&w, 1).iter().any(|c| c.action == BLOCK && c.target == 2));
        // ...while joint_candidates includes BLOCK(2) so robots 0 and 1 can swap simultaneously!
        assert!(joint_candidates(&w, 1).iter().any(|c| c.action == BLOCK && c.target == 2));

        let mut p = neutral_joint();
        set_weight(&mut p, BLOCK as usize, 0, 5.0);
        // Pair check: BLOCK(1) + BLOCK(2) is never picked together.
        let b1 = make_cand(&w, 0, BLOCK, 1, 1., 3., true);
        let b2_0 = make_cand(&w, 0, BLOCK, 2, 1., 3., false);
        let st_0 = make_cand(&w, 0, STAGE, 0, 1., 1., false);
        let b2_1 = make_cand(&w, 1, BLOCK, 2, 1., 3., false);
        let st_1 = make_cand(&w, 1, STAGE, 1, 1., 1., false);
        let st_2 = make_cand(&w, 2, STAGE, 2, 1., 1., false);
        let lists = [vec![b1, b2_0, st_0], vec![b2_1, st_1], vec![st_2]];
        let (picked, _) = choose_joint(&w, 0, &lists, &p, true, usize::MAX, &mut Random(1)).unwrap();
        assert!(joint_allowed(picked));
        assert!(picked[0].action == BLOCK || picked[1].action == BLOCK);
        assert!(!(picked[0].action == BLOCK && picked[1].action == BLOCK && picked[0].target + picked[1].target == 3));

        // Locking robot 0 on BLOCK(1) forbids robot 1 from choosing BLOCK(2).
        w.bots[0].tower = Tower::Leaving { until: w.t + 1.5 };
        let locked = joint_candidates(&w, 0);
        assert_eq!(locked.len(), 1);
        assert_eq!((locked[0].action, locked[0].target), (BLOCK, 1));
        let lists_locked = [locked, vec![b2_1, st_1], vec![st_2]];
        let (picked_locked, _) = choose_joint(&w, 0, &lists_locked, &p, true, usize::MAX, &mut Random(1)).unwrap();
        assert_eq!(picked_locked[0], Choice { action: BLOCK, target: 1 });
        assert_eq!(picked_locked[1], Choice { action: STAGE, target: 1 });
    }

    #[test]
    fn bounded_shortlist_keeps_rare_kind_original_indices_and_retries_exact() {
        let w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        let mut p = neutral_joint();
        // COLLECT dominates individually, while rare PASS at index 3 wins with COLLECT at index 2.
        set_weight(&mut p, COLLECT as usize, 1 + 11, -1.0); // shorter travel better
        set_weight(&mut p, PASS as usize, 0, -2.0);
        set_weight(&mut p, ACTIONS + PASS as usize, 1 + COLLECT as usize, 7.5);

        let lists = [
            vec![
                make_cand(&w, 0, COLLECT, 0, 1.0, 1., false),
                make_cand(&w, 0, COLLECT, 1, 2.0, 1., false),
                make_cand(&w, 0, COLLECT, 2, 0.2, 1., false),
                make_cand(&w, 0, PASS, 1, 1.0, 1., false),
            ],
            vec![
                make_cand(&w, 1, COLLECT, 3, 1.0, 1., false),
                make_cand(&w, 1, COLLECT, 4, 2.0, 1., false),
                make_cand(&w, 1, COLLECT, 5, 0.1, 1., false),
            ],
            vec![make_cand(&w, 2, STAGE, 0, 0.5, 1., false)],
        ];
        let bounded = assign_joint(&w, 0, &lists, &p, true, 2, &mut Random(3)).unwrap();
        let exact = assign_joint(&w, 0, &lists, &p, true, usize::MAX, &mut Random(3)).unwrap();
        assert_eq!(bounded.choices, [3, 2, 0]);
        assert_eq!(bounded.choices, exact.choices);
        assert!((bounded.value - exact.value).abs() < 1e-9);

        // Feasibility retry: robot 0's highest-scoring candidate is BLOCK(1), robot 1 is locked BLOCK(2).
        let mut p2 = neutral_joint();
        set_weight(&mut p2, BLOCK as usize, 0, 5.0);
        let infeas_lists = [
            vec![
                make_cand(&w, 0, BLOCK, 1, 0.1, 1., false),
                make_cand(&w, 0, BLOCK, 1, 0.2, 1., false),
                make_cand(&w, 0, BLOCK, 0, 0.3, 1., false),
            ],
            vec![make_cand(&w, 1, BLOCK, 2, 0.1, 1., true)],
            vec![make_cand(&w, 2, STAGE, 0, 0.1, 1., true)],
        ];
        let forced = assign_joint(&w, 0, &infeas_lists, &p2, true, 1, &mut Random(7)).unwrap();
        assert_eq!(forced.choices, [2, 0, 0]);
    }

    #[test]
    fn ties_are_not_forced_by_list_order() {
        let w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        let p = neutral_joint();
        let lists = [
            vec![
                make_cand(&w, 0, STAGE, 0, 1., 1., false),
                make_cand(&w, 0, STAGE, 1, 1., 1., false),
                make_cand(&w, 0, STAGE, 2, 1., 1., false),
            ],
            vec![make_cand(&w, 1, STAGE, 3, 1., 1., true)],
            vec![make_cand(&w, 2, STAGE, 4, 1., 1., true)],
        ];
        let seen: BTreeSet<usize> = (0..120)
            .map(|s| assign_joint(&w, 0, &lists, &p, true, usize::MAX, &mut Random(s)).unwrap().choices[0])
            .collect();
        assert_eq!(seen.len(), 3, "{seen:?}");
    }

    #[test]
    fn team_value_is_actor_permutation_invariant() {
        let w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        let mut p = neutral_joint();
        set_weight(&mut p, PASS as usize, 0, 0.4);
        set_weight(&mut p, COLLECT as usize, 0, 0.7);
        set_weight(&mut p, SCORE as usize, 0, 0.5);
        set_weight(&mut p, ACTIONS + PASS as usize, 1 + COLLECT as usize, 1.3);
        set_weight(&mut p, ACTIONS + COLLECT as usize, 1 + PASS as usize, 0.9);
        set_weight(&mut p, ACTIONS + SCORE as usize, 1 + pf::DEST_DIST, 0.8);

        let base_cands = [
            make_cand(&w, 0, PASS, 0, 0.5, 1.0, false),
            make_cand(&w, 1, COLLECT, 10, 1.2, 2.0, false),
            make_cand(&w, 2, SCORE, 2, 0.8, 1.5, false),
        ];
        let perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
        let mut values = Vec::new();
        for perm in perms {
            let mut wp = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
            for slot in 0..3 {
                wp.hw[slot] = w.hw[perm[slot]];
                wp.bots[slot].b.p = w.bots[perm[slot]].b.p;
                wp.bots[slot].load = w.bots[perm[slot]].load.clone();
                wp.bots[slot].choice = w.bots[perm[slot]].choice;
            }
            let lists: [Vec<Cand>; 3] = std::array::from_fn(|slot| {
                let mut c = base_cands[perm[slot]];
                c.x = coach::inputs(&wp, slot, &[c])[0][..20].try_into().unwrap();
                vec![c]
            });
            let a = assign_joint(&wp, 0, &lists, &p, true, usize::MAX, &mut Random(1)).unwrap();
            values.push(a.value);
        }
        for v in &values[1..] {
            assert!((v - values[0]).abs() < 1e-9, "{values:?}");
        }
    }

    #[test]
    fn hidden_facts_do_not_reach_pair_inputs() {
        let brain = Brain::Coach(coach::founder(Habits::default()));
        for t in [10., 40., 90., 140.] {
            for side in 0..2 {
                let mut w = at(t, 5, &brain);
                let l0 = joint_candidates(&w, side * 3);
                let l1 = joint_candidates(&w, side * 3 + 1);
                let sample = |w: &World| {
                    let mut out = Vec::new();
                    for a in l0.iter().take(6) {
                        for b in l1.iter().take(6) {
                            let x = pair_inputs(w, side * 3, a, side * 3 + 1, b);
                            assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.));
                            out.push(x);
                        }
                    }
                    out
                };
                let before = sample(&w);
                for j in (1 - side) * 3..(1 - side) * 3 + 3 {
                    w.bots[j].choice = Choice { action: PASS, target: 3 };
                    w.bots[j].b.goal = Some(v(1., 1.));
                    w.bots[j].b.want = v(1., 1.);
                    w.bots[j].done = !w.bots[j].done;
                    w.bots[j].decide = 0.;
                }
                for b in &mut w.bots {
                    b.form *= 1.3;
                }
                w.human[1 - side] = if w.human[1 - side] == DUMP { KEEP } else { DUMP };
                if t < AUTO_END {
                    w.winner = 1 - w.winner;
                }
                assert_eq!(before, sample(&w), "hidden leak at t={t} side={side}");
            }
        }
    }

    #[test]
    fn both_colours_see_identical_pair_features() {
        let brain = Brain::Coach(coach::founder(Habits::default()));
        let mut w = at(60., 9, &brain);
        for i in 0..3 {
            w.bots[i].choice = Choice { action: STAGE, target: i as u8 };
            w.hw[i + 3] = w.hw[i];
            let (p, vel) = (w.bots[i].b.p, w.bots[i].b.vel);
            w.bots[i + 3].b.p = rel(1, p);
            w.bots[i + 3].b.vel = rel_dir(1, vel);
            w.bots[i + 3].load = w.bots[i].load.clone();
            w.bots[i + 3].choice = w.bots[i].choice;
            (w.bots[i + 3].tower, w.bots[i + 3].chosen, w.bots[i + 3].done) =
                (w.bots[i].tower, w.bots[i].chosen, w.bots[i].done);
            w.bots[i + 3].skip = w.bots[i].skip;
        }
        let robots = w.bots.each_ref().map(|b| b.b.p);
        w.balls.retain(|b| {
            b.st == St::Floor
                && b.p.x < W / 2. - 0.1
                && robots.iter().all(|p| p.dist(b.p) > 1.5 && p.dist(rel(1, b.p)) > 1.5)
        });
        w.balls.iter_mut().for_each(|b| (b.vel, b.free) = (V::ZERO, 0.));
        let turned: Vec<Ball> = w.balls.iter().map(|b| Ball { p: rel(1, b.p), ..*b }).collect();
        w.balls.extend(turned);
        w.human = [KEEP; 2];
        w.score = [0; 2];
        let idle = Brain::Forced(STAGE);
        for b in &mut w.bots {
            (b.done, b.decide) = (false, 999.);
        }
        w.step(100, [&idle, &idle]);
        for i in 0..3 {
            w.bots[i + 3].b.p = rel(1, w.bots[i].b.p);
            w.bots[i + 3].b.vel = rel_dir(1, w.bots[i].b.vel);
            w.bots[i + 3].tower = w.bots[i].tower;
        }
        w.score = [0; 2];
        let (r0, r1) = (joint_candidates(&w, 0), joint_candidates(&w, 1));
        let (b0, b1) = (joint_candidates(&w, 3), joint_candidates(&w, 4));
        assert_eq!((r0.len(), r1.len()), (b0.len(), b1.len()));
        for (a_r, a_b) in r0.iter().zip(&b0) {
            for (c_r, c_b) in r1.iter().zip(&b1) {
                let xr = pair_inputs(&w, 0, a_r, 1, c_r);
                let xb = pair_inputs(&w, 3, a_b, 4, c_b);
                for k in 0..WIDTH {
                    assert!((xr[k] - xb[k]).abs() < 0.02, "pair input {k}: {} vs {}", xr[k], xb[k]);
                }
            }
        }
    }

    #[test]
    fn joint_decision_hook_skips_when_idle_and_human_uses_individual_rows() {
        let mut w = at(40., 3, &Brain::Coach(coach::founder(Habits::default())));
        let p = founder(Habits { hold: 1., space: 1. });
        let brain = Brain::JointCoach { policy: p.clone(), pairs: true };
        assert!(decide::is_joint(&brain));
        assert!(!decide::is_joint(&Brain::Manual { passes: true }));
        assert!(!decide::is_joint(&Brain::Coach(coach::founder(Habits::default()))));
        for k in 0..3 {
            w.bots[k].tower = Tower::Off;
            w.bots[k].done = false;
            w.bots[k].decide = w.t + 0.5;
        }
        let mut rng = Random(42);
        assert!(decide::joint_decision(&w, 0, &brain, &mut rng).is_none());
        assert_eq!(rng.0, 42, "idle check must not consume RNG");
        // A robot leaving the tower is noninterruptible and must not trigger reconsideration by itself.
        w.bots[1].tower = Tower::Leaving { until: w.t + 1.0 };
        w.bots[1].done = true;
        assert!(decide::joint_decision(&w, 0, &brain, &mut rng).is_none());
        assert_eq!(rng.0, 42, "leaving-only robot must not consume RNG");
        w.bots[1].tower = Tower::Off;
        w.bots[1].done = true;
        let picks = decide::joint_decision(&w, 0, &brain, &mut rng).unwrap();
        assert!(joint_allowed(picks));
        // Human outpost still works through decide::choose using individual rows 0..ACTIONS.
        let human_list = decide::human_candidates(&w, 0);
        let h_pick = decide::choose(&w, 1, &human_list, &brain, &mut Random(7));
        assert!(h_pick.action >= THROW);
    }

    #[test]
    fn es_skipped_rows_align_full_joint_and_no_pairs_control() {
        let c_full = EsConfig { duels: 4, duel_seeds: 2, pools: 2, pool_seeds: 1, snapshots: 4, ..EsConfig::for_budget(80, 0.) };
        let c_np = EsConfig { skipped_rows: ACTIONS, ..c_full.clone() };
        let full = evolution_strategy(neutral_joint(), 11, &c_full, |p, q, _| p.score(0, &[0.1; WIDTH]) - q.score(0, &[0.1; WIDTH]));
        let np = evolution_strategy(founder_no_pairs(Habits::default()), 11, &c_np, |p, q, _| p.score(0, &[0.1; WIDTH]) - q.score(0, &[0.1; WIDTH]));
        assert_eq!(full.report.weights, np.report.weights.map(|n| 2 * n));
        assert_eq!(full.report.finalists, np.report.finalists);
    }
}
