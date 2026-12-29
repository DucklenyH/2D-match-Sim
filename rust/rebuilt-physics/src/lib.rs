//! FUEL floor physics for the 2026 field: a port of `Fuel.step`/`Fuel.push` in fuel.js.
//!
//! Results must stay bit-identical to the JavaScript fallback, so the order of every
//! floating-point operation, bucket walk and moving-set visit is part of the contract.
//! Field constants come from JavaScript through `params`; nothing here allocates.
#![allow(static_mut_refs)]

const CAP: usize = 1024;
const COLS: i32 = 90;
const CELLS: usize = 90 * 43;
const QUEUE: usize = 4096;
const NONE: i16 = -1;
const GONE: u16 = u16::MAX;
const SOLIDS: usize = 6;
const PARAMS: usize = 9 + 4 * SOLIDS;

#[derive(Clone, Copy)]
#[repr(C)]
struct Piece {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}

/// Everything belonging to one match. JavaScript saves and restores these bytes
/// when it switches between live `Fuel` objects.
#[repr(C)]
struct State {
    piece: [Piece; CAP],
    cell: [i32; CAP],
    last: [i32; CAP],
    touch: [i32; CAP],
    // Buckets are doubly linked lists in the insertion order of the JS arrays.
    next: [i16; CAP],
    prev: [i16; CAP],
    head: [i16; CELLS],
    tail: [i16; CELLS],
    // Insertion-ordered set with JS `Set` iteration semantics: removal leaves a
    // tombstone, and a piece re-added during a walk is visited again.
    queue: [u16; QUEUE],
    slot: [i16; CAP],
    queued: usize,
    live: usize,
    cursor: usize,
}

#[repr(C)]
struct Output {
    dirty: [u16; CAP],
    picked: [u16; CAP],
    pairs: [i32; CAP],
    dirty_count: u32,
    picked_count: u32,
    pair_count: u32,
    marked: [bool; CAP],
}

struct Params {
    w: f64,
    h: f64,
    hub: f64,
    radius: f64,
    bump_half: f64,
    bump_low: f64,
    bump_high: f64,
    lane_half: f64,
    opening: f64,
    solids: [[f64; 4]; SOLIDS],
}

static mut RAW: [f64; PARAMS] = [0.0; PARAMS];
static mut FIELD: Params = Params {
    w: 0.0,
    h: 0.0,
    hub: 0.0,
    radius: 0.0,
    bump_half: 0.0,
    bump_low: 0.0,
    bump_high: 0.0,
    lane_half: 0.0,
    opening: 0.0,
    solids: [[0.0; 4]; SOLIDS],
};
static mut STATE: State = State {
    piece: [Piece {
        x: 0.0,
        y: 0.0,
        vx: 0.0,
        vy: 0.0,
    }; CAP],
    cell: [0; CAP],
    last: [0; CAP],
    touch: [0; CAP],
    next: [0; CAP],
    prev: [0; CAP],
    head: [0; CELLS],
    tail: [0; CELLS],
    queue: [0; QUEUE],
    slot: [0; CAP],
    queued: 0,
    live: 0,
    cursor: 0,
};
static mut OUT: Output = Output {
    dirty: [0; CAP],
    picked: [0; CAP],
    pairs: [0; CAP],
    dirty_count: 0,
    picked_count: 0,
    pair_count: 0,
    marked: [false; CAP],
};

static mut OBSERVATION: [f64; 6] = [0.; 6];

/// JS `Math.sign(v || 1)`.
#[inline(always)]
fn side(v: f64) -> f64 {
    if v < 0.0 {
        -1.0
    } else {
        1.0
    }
}

#[inline(always)]
fn clamp(v: f64, low: f64, high: f64) -> f64 {
    let v = if v > low { v } else { low };
    if v < high {
        v
    } else {
        high
    }
}

#[inline(always)]
fn min(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}

#[inline(always)]
fn cell_of(x: f64, y: f64) -> i32 {
    // Pieces are always inside the field, so truncation equals Math.floor.
    (x * 5.0) as i32 + COLS * (y * 5.0) as i32
}

impl Params {
    #[inline(always)]
    fn bump(&self, x: f64, y: f64) -> bool {
        let dx = (min(x, self.w - x) - self.hub).abs();
        if dx >= self.bump_half {
            return false;
        }
        let edge = min(y, self.h - y);
        !(dx < self.lane_half && edge < self.opening)
            && edge >= self.bump_low
            && edge < self.bump_high
    }

    #[inline(always)]
    fn constrain(&self, b: &mut Piece) {
        const REBOUND: f64 = 0.52;
        let r = self.radius;
        if b.x < r || b.x > self.w - r {
            b.x = clamp(b.x, r, self.w - r);
            b.vx *= -REBOUND;
        }
        if b.y < r || b.y > self.h - r {
            b.y = clamp(b.y, r, self.h - r);
            b.vy *= -REBOUND;
        }
        let local = min(b.x, self.w - b.x);
        if local > 5.75 || local > 1.45 && local < 3.5 {
            return;
        }
        for &[x, y, a, h] in &self.solids {
            let dx = b.x - x;
            let px = a + r - dx.abs();
            if px <= 0.0 {
                continue;
            }
            let dy = b.y - y;
            let py = h + r - dy.abs();
            if py <= 0.0 {
                continue;
            }
            if px < py {
                b.x += side(dx) * px;
                b.vx *= -REBOUND;
            } else {
                b.y += side(dy) * py;
                b.vy *= -REBOUND;
            }
        }
    }
}

impl State {
    fn reset(&mut self) {
        self.cell.fill(-1);
        self.last.fill(-1);
        self.touch.fill(-1);
        self.head.fill(NONE);
        self.tail.fill(NONE);
        self.slot.fill(NONE);
        self.queued = 0;
        self.live = 0;
        self.cursor = 0;
    }

    #[inline(always)]
    fn link(&mut self, id: usize, cell: i32) {
        let c = cell as usize;
        let tail = self.tail[c];
        self.prev[id] = tail;
        self.next[id] = NONE;
        if tail == NONE {
            self.head[c] = id as i16;
        } else {
            self.next[tail as usize] = id as i16;
        }
        self.tail[c] = id as i16;
        self.cell[id] = cell;
    }

    #[inline(always)]
    fn unlink(&mut self, id: usize) {
        let c = self.cell[id] as usize;
        let (prev, next) = (self.prev[id], self.next[id]);
        if prev == NONE {
            self.head[c] = next;
        } else {
            self.next[prev as usize] = next;
        }
        if next == NONE {
            self.tail[c] = prev;
        } else {
            self.prev[next as usize] = prev;
        }
    }

    #[inline(always)]
    fn wake(&mut self, id: usize) {
        if self.slot[id] != NONE {
            return;
        }
        if self.queued == QUEUE {
            self.compact();
        }
        self.queue[self.queued] = id as u16;
        self.slot[id] = self.queued as i16;
        self.queued += 1;
        self.live += 1;
    }

    #[inline(always)]
    fn sleep(&mut self, id: usize) {
        let slot = self.slot[id];
        if slot != NONE {
            self.queue[slot as usize] = GONE;
            self.slot[id] = NONE;
            self.live -= 1;
        }
    }

    /// Drop tombstones. Order is kept and an active walk resumes at the same piece.
    fn compact(&mut self) {
        let (mut kept, mut cursor) = (0, 0);
        for k in 0..self.queued {
            if k == self.cursor {
                cursor = kept;
            }
            let id = self.queue[k];
            if id != GONE {
                self.queue[kept] = id;
                self.slot[id as usize] = kept as i16;
                kept += 1;
            }
        }
        self.cursor = if self.cursor >= self.queued {
            kept
        } else {
            cursor
        };
        self.queued = kept;
    }
}

impl Output {
    fn clear(&mut self) {
        for k in 0..self.dirty_count as usize {
            self.marked[self.dirty[k] as usize] = false;
        }
        self.dirty_count = 0;
        self.picked_count = 0;
        self.pair_count = 0;
    }

    #[inline(always)]
    fn mark(&mut self, id: usize) {
        if !self.marked[id] {
            self.marked[id] = true;
            self.dirty[self.dirty_count as usize] = id as u16;
            self.dirty_count += 1;
        }
    }
}

#[no_mangle]
pub extern "C" fn abi() -> u32 {
    4
}

#[no_mangle]
pub extern "C" fn observation() -> *const f64 {
    std::ptr::addr_of!(OBSERVATION).cast()
}

#[no_mangle]
pub extern "C" fn count_supply(count: usize, zone: f64) {
    let (state, field) = unsafe { (&STATE, &FIELD) };
    let home_edge = zone + 1.2;
    let far_edge = field.w - zone - 1.18;
    let half = field.w / 2.;
    let mut supply = [0.; 6];
    for (piece, &cell) in state.piece[..count].iter().zip(&state.cell[..count]) {
        if cell < 0 {
            continue;
        }
        for (side, x) in [piece.x, field.w - piece.x].into_iter().enumerate() {
            let offset = 3 * side;
            if x < home_edge {
                supply[offset] += 1.;
            } else if x > half && x < far_edge {
                supply[offset + 1] += 1.;
            }
            if x >= home_edge && x <= far_edge {
                supply[offset + 2] += 1.;
            }
        }
    }
    unsafe { OBSERVATION = supply };
}

#[no_mangle]
pub extern "C" fn observe_regions(count: usize, side: u32, x: f64, y: f64, zone: f64) {
    let (state, field) = unsafe { (&STATE, &FIELD) };
    let home_edge = zone + 1.2;
    let far_edge = field.w - zone - 1.18;
    let half = field.w / 2.;
    let mut counts = [0.; 3];
    let mut nearest = [f64::INFINITY; 3];
    for (piece, &cell) in state.piece[..count].iter().zip(&state.cell[..count]) {
        if cell < 0 {
            continue;
        }
        let local_x = if side == 0 {
            piece.x
        } else {
            field.w - piece.x
        };
        let region = if local_x < home_edge {
            0
        } else if local_x <= half {
            1
        } else if local_x < far_edge {
            2
        } else {
            continue;
        };
        let dx = piece.x - x;
        let dy = piece.y - y;
        counts[region] += 1.;
        nearest[region] = nearest[region].min(dx * dx + dy * dy);
    }
    unsafe {
        OBSERVATION = [
            counts[0],
            counts[1],
            counts[2],
            nearest[0].sqrt(),
            nearest[1].sqrt(),
            nearest[2].sqrt(),
        ]
    };
}

fn patch_key(x: f64, y: f64) -> usize {
    // Pad the coarse grid by a cell for the neighboring lookups at the walls.
    (33 + x.floor() as i32 + 32 * y.floor() as i32) as usize
}

/// Select a FUEL target in piece ID order using the same floor state as step/push.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn find_fuel(
    count: usize,
    bx: f64,
    by: f64,
    speed: f64,
    space: f64,
    intake: f64,
    width: f64,
    zone: f64,
    slot_y: f64,
    avoided: i32,
    current: i32,
    region: i32,
    flags: u32,
    left_claim: i32,
    right_claim: i32,
) -> i32 {
    let (state, field) = unsafe { (&STATE, &FIELD) };
    let mut counts = [0u16; 384];
    let pieces = &state.piece[..count];
    let cells = &state.cell[..count];
    for (piece, &cell) in pieces.iter().zip(cells) {
        if cell >= 0 {
            counts[patch_key(piece.x, piece.y)] += 1;
        }
    }

    let mirrored = flags & 1 != 0;
    let auto = flags & 2 != 0;
    let tall = flags & 4 != 0;
    let neutral = flags & 8 != 0;
    let raid = flags & 16 != 0;
    let home = flags & 32 != 0;
    let relay = flags & 64 != 0;
    let half = field.w / 2.;
    let far = field.w - zone - 1.18;
    let home_edge = zone + 1.2;
    let lanes = [0.63, 2.48, field.h - 2.48, field.h - 0.63];
    let lanes = if tall { &lanes[1..3] } else { &lanes[..] };
    let claims = [left_claim, right_claim].map(|id| {
        if id >= 0 && cells[id as usize] >= 0 {
            Some(pieces[id as usize])
        } else {
            None
        }
    });
    let mut best = f64::INFINITY;
    let mut current_cost = f64::INFINITY;
    let mut chosen = -1;

    for (id, (piece, &cell)) in pieces.iter().zip(cells).enumerate() {
        if cell < 0 || id as i32 == avoided {
            continue;
        }
        let x = if mirrored { field.w - piece.x } else { piece.x };
        let y = if mirrored { field.h - piece.y } else { piece.y };
        if x > far || auto && x > half || relay && x < zone + 1.19 {
            continue;
        }
        if region >= 0 {
            let piece_region = if x < home_edge {
                0
            } else if x <= half {
                1
            } else if x < far {
                2
            } else {
                -1
            };
            if piece_region != region {
                continue;
            }
        }

        let dx = bx - piece.x;
        let dy = by - piece.y;
        let distance_squared = dx * dx + dy * dy;
        let mut nearby = 0;
        for ox in [-1., 0., 1.] {
            for oy in [-1., 0., 1.] {
                nearby += counts[patch_key(piece.x + ox, piece.y + oy)];
            }
        }
        let available = space.min(f64::from(nearby)).max(1.);
        let mut travel = distance_squared.sqrt() / speed;
        for hub in [field.hub, field.w - field.hub] {
            if (bx - hub) * (piece.x - hub) < 0. {
                let detour = lanes
                    .iter()
                    .map(|lane| (by - lane).abs() + (piece.y - lane).abs())
                    .fold(f64::INFINITY, f64::min);
                travel += 0.65 + detour / speed;
            }
        }
        let mut cost = (travel + 0.35 + available * intake / width) / available.sqrt();
        cost += 0.025 * (y - slot_y).abs();
        if neutral && x < 1.1 && distance_squared > 1. {
            cost += 1.5;
        }
        if raid && !auto && x < half && distance_squared > 1. {
            cost += 1.;
        }
        if home && x > home_edge {
            cost += 0.25;
        }

        let allied = claims
            .iter()
            .flatten()
            .filter(|claim| {
                let dx = claim.x - piece.x;
                let dy = claim.y - piece.y;
                (dx * dx + dy * dy).sqrt() < 1.35
            })
            .count();
        if allied != 0 {
            cost += allied as f64 * (1.8 - (f64::from(nearby) * 0.04).min(1.6)).max(0.2);
        }
        if id as i32 == current {
            current_cost = cost;
        }
        if cost < best {
            chosen = id as i32;
            best = cost;
        }
    }
    if current_cost.is_finite() && current_cost <= best * 1.25 + 0.08 {
        current
    } else {
        chosen
    }
}
#[no_mangle]
pub extern "C" fn capacity() -> u32 {
    CAP as u32
}
#[no_mangle]
pub extern "C" fn params() -> *const f64 {
    unsafe { RAW.as_ptr() }
}
#[no_mangle]
pub extern "C" fn param_count() -> u32 {
    PARAMS as u32
}
#[no_mangle]
pub extern "C" fn state() -> *const u8 {
    unsafe { (&STATE as *const State).cast() }
}
#[no_mangle]
pub extern "C" fn state_size() -> u32 {
    core::mem::size_of::<State>() as u32
}
#[no_mangle]
pub extern "C" fn cells() -> *const i32 {
    unsafe { STATE.cell.as_ptr() }
}
#[no_mangle]
pub extern "C" fn dirty() -> *const u16 {
    unsafe { OUT.dirty.as_ptr() }
}
#[no_mangle]
pub extern "C" fn picked() -> *const u16 {
    unsafe { OUT.picked.as_ptr() }
}
#[no_mangle]
pub extern "C" fn pairs() -> *const i32 {
    unsafe { OUT.pairs.as_ptr() }
}
#[no_mangle]
pub extern "C" fn picked_count() -> u32 {
    unsafe { OUT.picked_count }
}
#[no_mangle]
pub extern "C" fn pair_count() -> u32 {
    unsafe { OUT.pair_count }
}
#[no_mangle]
pub extern "C" fn moving_count() -> u32 {
    unsafe { STATE.live as u32 }
}
#[no_mangle]
pub extern "C" fn is_moving(id: usize) -> u32 {
    unsafe { (STATE.slot[id] != NONE) as u32 }
}

/// Read the constants JavaScript wrote to `params`.
#[no_mangle]
pub extern "C" fn configure() {
    unsafe {
        let mut solids = [[0.0; 4]; SOLIDS];
        for (k, solid) in solids.iter_mut().enumerate() {
            solid.copy_from_slice(&RAW[9 + 4 * k..13 + 4 * k]);
        }
        FIELD = Params {
            w: RAW[0],
            h: RAW[1],
            hub: RAW[2],
            radius: RAW[3],
            bump_half: RAW[4],
            bump_low: RAW[5],
            bump_high: RAW[6],
            lane_half: RAW[7],
            opening: RAW[8],
            solids,
        };
    }
}

#[no_mangle]
pub extern "C" fn reset() {
    unsafe {
        STATE.reset();
        OUT.clear();
    }
}

#[no_mangle]
pub extern "C" fn place(id: usize, x: f64, y: f64, vx: f64, vy: f64) {
    unsafe {
        STATE.piece[id] = Piece { x, y, vx, vy };
        STATE.link(id, cell_of(x, y));
        if vx != 0.0 || vy != 0.0 {
            STATE.wake(id);
        }
    }
}

#[no_mangle]
pub extern "C" fn remove(id: usize) {
    unsafe {
        if STATE.cell[id] >= 0 {
            STATE.unlink(id);
            STATE.cell[id] = -1;
        }
        STATE.sleep(id);
    }
}

/// Advance every moving piece by 0.05 s. Returns how many ids `dirty` lists.
#[no_mangle]
pub extern "C" fn step() -> u32 {
    let (state, out, field) = unsafe { (&mut STATE, &mut OUT, &FIELD) };
    out.clear();
    state.cursor = 0;
    let mut visits = [0u8; CAP];
    while state.cursor < state.queued {
        let id = state.queue[state.cursor];
        state.cursor += 1;
        if id == GONE {
            continue;
        }
        let id = id as usize;
        // As in Fuel.step, defer a repeated wake cycle to the next physics step.
        if visits[id] >= 16 {
            continue;
        }
        visits[id] += 1;
        out.mark(id);
        let mut f = state.piece[id];
        if field.bump(f.x, f.y) {
            let away = f.x
                - if f.x < field.w / 2.0 {
                    field.hub
                } else {
                    field.w - field.hub
                };
            let sign = if away > 0.0 {
                1.0
            } else if away < 0.0 {
                -1.0
            } else {
                0.0
            };
            f.vx += sign * 9.81 * 0.259 * 0.05 * 5.0 / 7.0;
        }
        f.x += f.vx * 0.05;
        f.y += f.vy * 0.05;
        f.vx *= 0.94;
        f.vy *= 0.94;
        field.constrain(&mut f);
        let c = cell_of(f.x, f.y);
        for row in [c - COLS, c, c + COLS] {
            for j in row - 1..=row + 1 {
                if j < 0 || j >= CELLS as i32 {
                    continue;
                }
                let mut g = state.head[j as usize];
                while g != NONE {
                    let other = g as usize;
                    g = state.next[other];
                    if other == id {
                        continue;
                    }
                    let p = &mut state.piece[other];
                    let dx = f.x - p.x;
                    let dy = f.y - p.y;
                    let d2 = dx * dx + dy * dy;
                    if d2 >= 0.0225 || d2 == 0.0 {
                        continue;
                    }
                    let d = d2.sqrt();
                    let nx = dx / d;
                    let ny = dy / d;
                    let closing = (f.vx - p.vx) * nx + (f.vy - p.vy) * ny;
                    let impulse = 0.76 * if closing <= 0.0 { closing } else { 0.0 };
                    f.x += nx * (0.15 - d) * 0.76;
                    f.y += ny * (0.15 - d) * 0.76;
                    f.vx -= nx * impulse;
                    f.vy -= ny * impulse;
                    if impulse < -0.015 {
                        p.vx += nx * impulse;
                        p.vy += ny * impulse;
                        state.wake(other);
                    }
                }
            }
        }
        field.constrain(&mut f);
        let next = cell_of(f.x, f.y);
        if next != state.cell[id] {
            state.unlink(id);
            state.link(id, next);
        }
        if f.vx * f.vx + f.vy * f.vy < 0.004 {
            f.vx = 0.0;
            f.vy = 0.0;
            state.sleep(id);
        }
        state.piece[id] = f;
    }
    state.cursor = 0;
    state.compact();
    out.dirty_count
}

/// One robot against the floor. `reach2`/`touch2` are the squared pickup and contact
/// distances, `cos`/`sin` the heading used when a piece sits exactly on the robot.
/// Returns how many ids `dirty` lists; pickups and contact pairs have their own lists.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn push(
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    r: f64,
    cos: f64,
    sin: f64,
    reach2: f64,
    touch2: f64,
    span: i32,
    mut slots: i32,
    robot: i32,
    tick: i32,
) -> u32 {
    let (state, out, field) = unsafe { (&mut STATE, &mut OUT, &FIELD) };
    out.clear();
    let reach = r + field.radius;
    let c = cell_of(x, y);
    let mut row = c - span * COLS;
    while row <= c + span * COLS {
        for j in row - span..=row + span {
            if j < 0 || j >= CELLS as i32 {
                continue;
            }
            let mut k = state.tail[j as usize];
            while k != NONE {
                let id = k as usize;
                k = state.prev[id];
                let mut f = state.piece[id];
                let dx = f.x - x;
                let dy = f.y - y;
                let d2 = dx * dx + dy * dy;
                if slots > 0 && d2 <= reach2 {
                    state.unlink(id);
                    state.cell[id] = -1;
                    state.sleep(id);
                    out.picked[out.picked_count as usize] = id as u16;
                    out.picked_count += 1;
                    slots -= 1;
                    continue;
                }
                if d2 > touch2 {
                    continue;
                }
                if state.last[id] == tick && state.touch[id] >= 0 && state.touch[id] != robot {
                    out.pairs[out.pair_count as usize] = state.touch[id];
                    out.pair_count += 1;
                }
                state.touch[id] = robot;
                state.last[id] = tick;
                let d = d2.sqrt();
                let (nx, ny) = if d != 0.0 {
                    (dx / d, dy / d)
                } else {
                    (cos, sin)
                };
                f.x = x + nx * reach;
                f.y = y + ny * reach;
                field.constrain(&mut f);
                let impulse = clamp(
                    (vx - f.vx) * nx + (vy - f.vy) * ny + (reach - d) * 8.0,
                    0.0,
                    4.0,
                );
                f.vx += nx * impulse;
                f.vy += ny * impulse;
                state.piece[id] = f;
                state.wake(id);
                out.mark(id);
            }
        }
        row += COLS;
    }
    out.dirty_count
}
