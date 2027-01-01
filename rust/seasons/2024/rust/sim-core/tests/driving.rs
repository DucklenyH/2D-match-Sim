//! Steering, routing and contact on a small field without any game rules.
use sim_core::{
    traffic::{Driver, steer},
    *,
};
use std::array::from_fn;

const DT: f64 = 0.05;
const SIZE: V = v(16., 8.);

fn field() -> Field {
    let solids = [
        (4., 4., 1.1),
        (12., 4., 1.1),
        (8., 1.6, 0.5),
        (8., 6.4, 0.5),
    ];
    Field {
        size: SIZE,
        solids: solids.map(|(x, y, r)| Circle { p: v(x, y), r }).to_vec(),
    }
}
fn body(p: V, goal: V, side: usize) -> Body {
    Body {
        p,
        goal: Some(goal),
        side,
        r: 0.43,
        speed: 4.2,
        accel: 7.,
        driving: true,
        ..Default::default()
    }
}
/// Drive up to six bodies to their goals like a game does. Return each arrival time.
fn drive(field: &Field, bodies: &mut [Body], seconds: f64) -> Vec<f64> {
    let graph = Graph::new(field, 0.45);
    let n = bodies.len();
    let mut paths = vec![Route::default(); n];
    for (path, b) in paths.iter_mut().zip(bodies.iter()) {
        graph.route(b.p, b.goal.unwrap(), path)
    }
    let mut arrived = vec![f64::INFINITY; n];
    for tick in 0..(seconds / DT) as usize {
        for (i, b) in bodies.iter_mut().enumerate() {
            let delta = paths[i].point(&graph, b.p) - b.p;
            let left = delta.len() + paths[i].remaining();
            b.want = delta.unit() * b.speed.min((1.6 * b.accel * left).sqrt());
            if left < 0.25 {
                arrived[i] = arrived[i].min(tick as f64 * DT);
                b.want = V::ZERO
            }
        }
        let view = from_fn(|i| Driver {
            b: bodies.get(i).copied().unwrap_or_default(),
            ignore: i >= n,
            ..Default::default()
        });
        for (i, b) in bodies.iter_mut().enumerate() {
            b.want = steer(i, &view, field, DT, 0.15);
            b.advance(DT, false);
            field.contain(b);
        }
        for j in 1..n {
            let (left, right) = bodies.split_at_mut(j);
            for a in left {
                field.resolve(a, &mut right[0], 0.6);
            }
        }
        for b in bodies.iter() {
            // Six bodies pressed together may overlap a solid by a hair.
            assert!(field.clear(b.p, b.r - 0.05), "in a solid at {:?}", b.p)
        }
    }
    arrived
}

#[test]
fn routes_go_round_every_obstacle() {
    let f = field();
    let g = Graph::new(&f, 0.45);
    let mut rng = Random(3);
    let mut free = || {
        loop {
            let p = v(rng.draw() * SIZE.x, rng.draw() * SIZE.y);
            if f.clear(p, 0.6) {
                return p;
            }
        }
    };
    for _ in 0..500 {
        let (a, b) = (free(), free());
        let mut path = Route::default();
        g.route(a, b, &mut path);
        let points = [&[a], &path.points[..path.len]].concat();
        assert_eq!(*points.last().unwrap(), b);
        let length: f64 = points.windows(2).map(|w| w[0].dist(w[1])).sum();
        assert!(length < 1.3 * a.dist(b) + 1., "{length}, {}", a.dist(b));
        for w in points.windows(2) {
            for k in 0..=50 {
                let p = w[0] + (w[1] - w[0]) * (k as f64 / 50.);
                assert!(f.clear(p, 0.4), "{a:?} to {b:?} cuts through {p:?}")
            }
        }
    }
}

#[test]
fn a_robot_drives_round_obstacles_without_delay() {
    for (a, b) in [
        (v(2., 4.), v(14., 4.)),
        (v(8., 7.5), v(8., 0.5)),
        (v(2.4, 4.), v(5.6, 4.)),
        (v(0.5, 0.5), v(15.5, 7.5)),
    ] {
        for (a, b) in [(a, b), (b, a)] {
            let time = drive(&field(), &mut [body(a, b, 0)], 10.)[0];
            assert!(time < 1.2 * a.dist(b) / 4.2 + 1.5, "{a:?} {b:?} {time}")
        }
    }
}

#[test]
fn two_robots_that_meet_both_get_through() {
    // In the open, across an obstacle and through the narrow gap in the middle.
    for (a, b) in [
        (v(1., 1.), v(15., 1.)),
        (v(1., 4.), v(15., 4.)),
        (v(6., 4.), v(10., 4.)),
        (v(8., 2.7), v(8., 5.3)),
    ] {
        for side in [0, 1] {
            let mut pair = [body(a, b, 0), body(b, a, side)];
            for time in drive(&field(), &mut pair, 14.) {
                assert!(time < 1.5 * a.dist(b) / 4.2 + 2.5, "{a:?} {b:?} {time}")
            }
        }
    }
}

#[test]
fn six_robots_in_traffic_all_arrive() {
    let spots = [
        v(1., 1.),
        v(1., 4.),
        v(1., 7.),
        v(15., 1.),
        v(15., 4.),
        v(15., 7.),
    ];
    for shift in 1..6 {
        let mut bodies: [Body; 6] = from_fn(|i| body(spots[i], spots[(i + shift) % 6], i / 3));
        let times = drive(&field(), &mut bodies, 20.);
        assert!(times.iter().all(|&t| t < 12.), "shift {shift}: {times:?}")
    }
}

#[test]
fn contact_separates_pushes_and_respects_docked_robots() {
    let f = field();
    let moving = |x, vx, side| Body {
        vel: v(vx, 0.),
        ..body(v(x, 2.5), v(x, 2.5), side)
    };
    // Equal opponents head-on share the push and lose their closing speed.
    let (mut a, mut b) = (moving(5.9, 3., 0), moving(6.6, -3., 1));
    assert!(f.resolve(&mut a, &mut b, 0.6).is_some());
    assert!((a.p.dist(b.p) - a.r - b.r).abs() < 1e-9);
    assert!((a.p.x + b.p.x - 12.5).abs() < 1e-9 && (a.vel.x - b.vel.x).abs() < 1e-9);
    // A moving robot pushes a standing one, and momentum is kept.
    let (mut a, mut b) = (moving(5.9, 3., 0), moving(6.6, 0., 1));
    f.resolve(&mut a, &mut b, 0.6);
    assert!(b.vel.x > 1. && (a.vel.x + b.vel.x - 3.).abs() < 1e-9);
    // A docked robot stays, whichever way round the pair is given.
    for swap in [false, true] {
        let (mut a, mut b) = (moving(5.9, 3., 0), moving(6.6, 0., 1));
        b.docked = true;
        if swap {
            f.resolve(&mut b, &mut a, 0.6);
        } else {
            f.resolve(&mut a, &mut b, 0.6);
        }
        assert_eq!((b.p, b.vel), (v(6.6, 2.5), V::ZERO));
        assert!(a.p.dist(b.p) >= a.r + b.r - 1e-9)
    }
    // A partner that is working is not pushed away by one that drives past.
    let (mut a, mut b) = (moving(5.9, 3., 0), moving(6.6, 0., 0));
    b.staged = true;
    f.resolve(&mut a, &mut b, 0.6);
    assert_eq!(b.p, v(6.6, 2.5));
    // Without overlap nothing happens.
    assert!(
        f.resolve(&mut moving(5., 3., 0), &mut moving(6.6, 0., 1), 0.6)
            .is_none()
    )
}

#[test]
fn steering_is_the_same_for_both_colours() {
    let f = field();
    let mirror = |p: V| v(SIZE.x - p.x, p.y);
    let mut rng = Random(11);
    let mut turned = 0;
    for _ in 0..3000 {
        let mut point = || v(1. + 14. * rng.draw(), 1. + 6. * rng.draw());
        let red: [Driver; 6] = from_fn(|i| {
            let mut b = body(point(), point(), i / 3);
            b.vel = (point() - v(8., 4.)) * 0.5;
            b.want = (b.goal.unwrap() - b.p).unit() * b.speed;
            Driver {
                b,
                guessed: i > 2,
                ..Default::default()
            }
        });
        let blue: [Driver; 6] = from_fn(|i| {
            let mut d = red[i];
            d.b.side = 1 - d.b.side;
            d.b.p = mirror(d.b.p);
            d.b.goal = d.b.goal.map(mirror);
            d.b.vel.x *= -1.;
            d.b.want.x *= -1.;
            d
        });
        let (a, b) = (steer(0, &red, &f, DT, 0.15), steer(0, &blue, &f, DT, 0.15));
        assert!(a.dist(v(-b.x, b.y)) < 1e-9, "{a:?} {b:?}");
        let straight = red[0].b.vel + (red[0].b.want - red[0].b.vel).cap(7. * DT);
        turned += usize::from(a.dist(straight) > 1e-6);
    }
    assert!(turned > 300, "only {turned} situations needed steering")
}
