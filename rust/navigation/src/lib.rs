const MAX_NODES: usize = 50;
const CHARGED_WIDTH: f64 = 16.54;
const CHARGED_HEIGHT: f64 = 8.02;
const REEF_WIDTH: f64 = 17.55;
const REEF_HEIGHT: f64 = 8.05;

#[link(wasm_import_module = "math")]
extern "C" {
    fn hypot(x: f64, y: f64) -> f64;
    fn sin(x: f64) -> f64;
    fn cos(x: f64) -> f64;
}

#[derive(Clone, Copy, Default)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn distance(self, other: Self) -> f64 {
        // Use the host's rounding for edge weights and sampling thresholds.
        unsafe { hypot(self.x - other.x, self.y - other.y) }
    }
}

static mut ROUTE: [f64; MAX_NODES * 2] = [0.; MAX_NODES * 2];

#[no_mangle]
pub extern "C" fn route_output() -> *mut f64 {
    std::ptr::addr_of_mut!(ROUTE).cast()
}

fn shortest_route(
    nodes: &[Point],
    first_neighbor: usize,
    visible: impl Fn(Point, Point) -> bool,
) -> usize {
    let mut costs = [f64::INFINITY; MAX_NODES];
    let mut previous = [0; MAX_NODES];
    let mut visited = [false; MAX_NODES];
    costs[0] = 0.;

    for _ in 0..nodes.len() {
        let mut best = None;
        for i in 0..nodes.len() {
            if !visited[i] && costs[i] < best.map_or(f64::INFINITY, |j| costs[j]) {
                best = Some(i);
            }
        }
        let Some(u) = best else { break };
        if u == 1 {
            let mut reversed = [0; MAX_NODES];
            let mut length = 0;
            let mut node = u;
            while node != 0 {
                reversed[length] = node;
                length += 1;
                node = previous[node];
            }
            // Each Wasm instance processes calls synchronously. JS copies the result
            // before running another query on the same instance.
            let output = route_output();
            for (i, &index) in reversed[..length].iter().rev().enumerate() {
                unsafe {
                    output.add(2 * i).write(nodes[index].x);
                    output.add(2 * i + 1).write(nodes[index].y);
                }
            }
            return length;
        }
        visited[u] = true;
        for v in first_neighbor..nodes.len() {
            if !visited[v] && visible(nodes[u], nodes[v]) {
                let cost = costs[u] + nodes[u].distance(nodes[v]);
                if cost < costs[v] {
                    costs[v] = cost;
                    previous[v] = u;
                }
            }
        }
    }
    0
}

fn charged_blocked(p: Point, margin: f64, approaching: bool) -> bool {
    for x in [p.x, CHARGED_WIDTH - p.x] {
        if (x < 1.43 + margin && p.y > 2.52 - margin)
            || (x < 3.36 + margin && (p.y - 2.52).abs() < margin + 0.07)
            || (!approaching
                && (x - 3.94).abs() < 0.965 + margin
                && (p.y - 5.27).abs() < 1.235 + margin)
        {
            return true;
        }
    }
    false
}

fn charged_visible(a: Point, b: Point, margin: f64, approaching: bool, step: f64) -> bool {
    let n = (a.distance(b) / step).ceil();
    let mut j = 1.;
    while j <= n {
        let p = Point::new(a.x + (b.x - a.x) * j / n, a.y + (b.y - a.y) * j / n);
        if charged_blocked(p, margin, approaching) {
            return false;
        }
        j += 1.;
    }
    true
}

#[no_mangle]
pub extern "C" fn charged_segment(
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    margin: f64,
    approaching: i32,
    step: f64,
) -> i32 {
    i32::from(charged_visible(
        Point::new(ax, ay),
        Point::new(bx, by),
        margin,
        approaching != 0,
        step,
    ))
}

#[no_mangle]
pub extern "C" fn charged_route(
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    margin: f64,
    approaching: i32,
) -> usize {
    let approaching = approaching != 0;
    let mut nodes = [Point::default(); MAX_NODES];
    nodes[0] = Point::new(ax, ay);
    nodes[1] = Point::new(bx, by);
    let mut length = 2;
    for mirrored in [false, true] {
        for xx in [
            1.43 + margin + 0.12,
            2.975 - margin - 0.12,
            4.905 + margin + 0.12,
            3.36 + margin + 0.12,
        ] {
            for y in [
                2.52 - margin - 0.2,
                2.52 + margin + 0.2,
                4.035 - margin - 0.12,
                6.505 + margin + 0.12,
            ] {
                let p = Point::new(if mirrored { CHARGED_WIDTH - xx } else { xx }, y);
                if y > margin
                    && y < CHARGED_HEIGHT - margin
                    && !charged_blocked(p, margin, approaching)
                {
                    nodes[length] = p;
                    length += 1;
                }
            }
        }
    }
    shortest_route(&nodes[..length], 0, |a, b| {
        charged_visible(a, b, margin, approaching, 0.1)
    })
}

const REEF_SOLIDS: [(Point, f64); 3] = [
    (Point { x: 4.49, y: 4.025 }, 0.959),
    (
        Point {
            x: REEF_WIDTH - 4.49,
            y: 4.025,
        },
        0.959,
    ),
    (Point { x: 8.775, y: 4.025 }, 0.29),
];

fn reef_valid(p: Point, size: f64) -> bool {
    p.x >= size / 2. + 0.05
        && p.x <= REEF_WIDTH - size / 2. - 0.05
        && p.y >= size / 2. + 0.05
        && p.y <= REEF_HEIGHT - size / 2. - 0.05
        && p.x.min(REEF_WIDTH - p.x) + p.y.min(REEF_HEIGHT - p.y) >= 1.6 + size * 0.71
}

fn reef_visible(a: Point, b: Point, size: f64, clearance: f64) -> bool {
    if !reef_valid(b, size) {
        return false;
    }
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let squared = dx * dx + dy * dy;
    REEF_SOLIDS.iter().all(|&(obstacle, radius)| {
        let fraction = if squared != 0. {
            (((obstacle.x - a.x) * dx + (obstacle.y - a.y) * dy) / squared).clamp(0., 1.)
        } else {
            0.
        };
        Point::new(a.x + fraction * dx, a.y + fraction * dy).distance(obstacle)
            >= (radius + clearance - 0.025).min(a.distance(obstacle) - 0.001)
    })
}

#[no_mangle]
pub extern "C" fn reef_route(ax: f64, ay: f64, bx: f64, by: f64, size: f64) -> usize {
    let start = Point::new(ax, ay);
    let end = Point::new(bx, by);
    let clearance = size / 2. + 0.06;
    if reef_visible(start, end, size, clearance) {
        return 1;
    }
    let mut nodes = [Point::default(); MAX_NODES];
    nodes[0] = start;
    nodes[1] = end;
    let mut length = 2;
    for (obstacle, radius) in REEF_SOLIDS {
        for k in 0..16 {
            let angle = f64::from(k) * std::f64::consts::PI / 8.;
            let offset = radius + clearance + 0.12;
            let p = unsafe {
                Point::new(
                    obstacle.x + cos(angle) * offset,
                    obstacle.y + sin(angle) * offset,
                )
            };
            if reef_valid(p, size) {
                nodes[length] = p;
                length += 1;
            }
        }
    }
    shortest_route(&nodes[..length], 1, |a, b| {
        reef_visible(a, b, size, clearance)
    })
}
