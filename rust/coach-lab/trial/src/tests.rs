//! Manual rules checked by forced situations, both colours, plus whole-match invariants.
use crate::{control::*, field::*, world::*};
use sim_core::{discovery::Policy, *};

#[test]
fn assigned_hardware_and_referee_are_independent_of_coach_and_recording() {
    let joint = Policy::new(2 * A, crate::coach::WIDTH);
    let independent = Policy::new(A, crate::coach::WIDTH);
    let lineup = [7, 0, 5, 2, 4, 1];
    for swap in [false, true] {
        let run = |record| {
            let mut brains = [Brain::Coach(&joint, true), Brain::Coach(&independent, false)];
            if swap {
                brains.swap(0, 1);
            }
            let mut game = World::new(lineup, brains, 123, Rules { record, ..Rules::default() });
            let initial = game.coach_steps;
            for _ in 0..STEPS {
                game.step();
                assert_eq!(game.count(), 500);
                for (i, bot) in game.bots.iter().enumerate() {
                    assert_eq!(bot.k.name, ROSTER[lineup[i]].name);
                    assert_eq!(game.balls.iter().filter(|x| x.at == At::Held(i)).count(),
                               usize::from(bot.ball.is_some()));
                }
            }
            assert!(game.coach_steps[usize::from(swap)] > initial[usize::from(swap)]);
            (game.score(), game.coach_steps)
        };
        assert_eq!(run(true), run(false));
    }
}

fn world(seed: u32) -> World<'static> {
    World::new(roster(seed), [Brain::Manual, Brain::Manual], seed, Rules::default())
}
/// Take every loose or carried ball out of play so a test can place its own.
fn empty(t: f64) -> World<'static> {
    let mut g = world(1);
    g.t = t;
    for b in &mut g.balls {
        b.at = At::Floor;
        b.p = v(7., 4.1)
    }
    for b in &mut g.bots {
        b.ball = None;
        b.k.hit = [1.; 3]
    }
    g
}
fn give(g: &mut World, i: usize, n: usize) {
    g.balls[n].at = At::Held(i);
    g.bots[i].ball = Some(n)
}
#[test]
fn hoops_score_by_phase_order_and_capacity() {
    for s in 0..2 {
        let i = s * 3;
        let mut g = empty(5.);
        for (n, k) in [2, 2, 2, 1, 0].into_iter().enumerate() {
            give(&mut g, i, n);
            g.dunk(i, k)
        }
        assert_eq!(g.score()[s], 47., "AUTO ignores the fill order and limit");
        assert_eq!(g.stack(s), [0; 3]);
        assert!(matches!(g.balls[0].at, At::Human(to, _, _) if to == 1 - s));
        let mut g = empty(50.);
        give(&mut g, i, 0);
        g.dunk(i, 2);
        assert_eq!(g.score()[s], 0., "high is closed until low and middle fill");
        let mut n = 1;
        for (k, m) in [(0, 7), (1, 5), (2, 3)] {
            for _ in 0..m {
                give(&mut g, i, n);
                g.dunk(i, k);
                n += 1
            }
        }
        assert_eq!(g.stack(s), CAP);
        assert_eq!(g.score()[s], 48., "extra balls score nothing");
        assert_eq!(g.score()[1 - s], 0.);
        for _ in 0..99 {
            g.enter(s, s)
        }
        assert_eq!((g.stack(s), g.tank[s]), (CAP, 99));
        g.enter(s, s);
        assert_eq!((g.stack(s), g.tank[s], g.drain[s]), ([0; 3], 0, 100));
        assert_eq!(g.score()[s], 48., "a clear keeps earned points");
        assert_eq!(g.balls.iter().filter(|b| matches!(b.at, At::Human(to, _, _) if to == 1 - s)).count(), 16);
        g.active[s] = 60.;
        give(&mut g, i, 29);
        g.dunk(i, 1);
        assert_eq!(g.score()[s], 58.)
    }
}
#[test]
fn tanks_follow_the_phase() {
    for s in 0..2 {
        let mut g = empty(14.95);
        g.enter(s, s);
        g.t = 15.;
        assert!(!g.auto());
        g.enter(s, s);
        assert_eq!((g.score()[s], g.tank[s]), (0.5, 1));
        g.t = 114.95;
        g.enter(s, s);
        assert_eq!((g.score()[s], g.tank[s]), (0.5, 2));
        g.t = 115.;
        for _ in 0..150 {
            g.enter(s, s)
        }
        assert!((g.score()[s] - 50.5).abs() < 1e-9);
        assert_eq!(g.stats[s].clears, 0., "no clear in the ENDGAME");
        g.t = 50.;
        for _ in 0..300 {
            g.enter(s, 2)
        }
        assert_eq!(g.bonus, [3, 3], "both alliances earn each bonus");
        for _ in 0..98 {
            g.enter(1 - s, s)
        }
        assert_eq!((g.stats[s].clears, g.stats[1 - s].forced_clears), (1., 1.))
    }
}
#[test]
fn stacks_pay_only_when_full_at_the_end() {
    let mut g = empty(50.);
    for (n, (s, k)) in [(0, 0, 6), (0, 1, 4), (0, 2, 1), (1, 0, 5), (1, 1, 4)].into_iter().flat_map(|(s, k, m)| vec![(s, k); m]).enumerate() {
        g.balls[n].at = At::Hoop(s, k)
    }
    for b in &mut g.balls[20..] {
        b.p = v(1., 7.6)
    }
    for b in &mut g.bots {
        b.stop_for_test()
    }
    g.tick = STEPS - 1;
    g.step();
    assert_eq!([g.stats[0].stacks, g.stats[1].stacks], [40., 20.])
}
#[test]
fn lane_scores_match_the_original() {
    let mut r = Random(9);
    let mut draw = |n: usize| (0..n).map(|_| 2. * r.draw() - 1.).collect::<Vec<f64>>();
    let p: Policy = serde_json::from_value(serde_json::json!({"actions": 4, "features": 75, "weights": draw(4 * 230)})).unwrap();
    for n in 0..4000 {
        let x = draw(75);
        assert!((p.score(n % 4, &x) - p.score_lanes(n % 4, &x)).abs() < 1e-12)
    }
}
#[test]
fn protected_places() {
    for s in 0..2 {
        assert!(safe(s, w(s, DOCK[0])) && safe(s, w(s, STATION[1])));
        assert!(!safe(1 - s, w(s, DOCK[0])));
        assert!(safe(s, w(s, v(1.8, 6.5))), "fully in the tank zone");
        assert!(!safe(s, w(s, v(1.8, 6.2))), "partly in the tank zone is not enough");
        for d in DOCK.into_iter().chain(STATION).chain(WAITS) {
            assert!(clear(w(s, d), R), "{d:?}")
        }
        for a in [330f64, 274., 386.] {
            let (y, x) = a.to_radians().sin_cos();
            assert!(clear(w(s, TANK + v(x, y) * 1.14), R))
        }
    }
    assert!(DOCK[0].dist(DOCK[2]) > 1.0 && DOCK[1].dist(DOCK[2]) > 1.0);
}
#[test]
fn contact_foul_goes_to_the_protected_side_once() {
    for s in 0..2 {
        let mut g = empty(50.);
        g.tick = 1000;
        for b in &mut g.bots {
            b.stop_for_test()
        }
        let spots = [v(14.34, 6.22), v(3., 3.), v(5., 3.), v(14.34, 5.25), v(9., 2.), v(11., 2.5)];
        for i in 0..6 {
            g.bots[(i + s * 3) % 6].b.p = w(s, spots[i])
        }
        for _ in 0..20 {
            g.step()
        }
        assert_eq!(g.stats[s].foul, 10.);
        assert_eq!(g.stats[1 - s].foul, 0.)
    }
}
#[test]
fn whole_matches_conserve_pieces_and_repeat() {
    let zero = Policy::new(A, F);
    for seed in 0..6 {
        let mut last = None;
        for record in [false, true] {
            let brain = if seed % 2 == 0 { [Brain::Manual, Brain::Manual] } else { [Brain::Learned(&zero), Brain::Manual] };
            let mut g = World::new(roster(seed), brain, seed, Rules { record, ..Rules::default() });
            while g.tick < STEPS {
                g.step();
                assert_eq!(g.count(), 500);
                for (i, b) in g.bots.iter().enumerate() {
                    assert!(clear(b.b.p, R - 0.06), "robot {i} at {:?}", b.b.p);
                    assert_eq!(g.balls.iter().filter(|x| x.at == At::Held(i)).count(), b.ball.is_some() as usize);
                    assert!(b.elec <= b.k.cap as usize)
                }
                assert!(g.t < 75.05 || g.human.iter().all(|h| h.elec == 0), "all electrolytes in before 60 s remain");
                for s in 0..2 {
                    assert!(g.stack(s).iter().zip(CAP).all(|(n, c)| *n <= c))
                }
            }
            let result = (g.score(), g.sink);
            if let Some(l) = last {
                assert_eq!(l, result, "recording changed the match")
            }
            last = Some(result)
        }
    }
}
#[test]
fn colours_are_even() {
    use rayon::prelude::*;
    let d: Vec<f64> = (0..240u32)
        .into_par_iter()
        .map(|s| {
            let r = roster(s);
            let g = World::new([r[0], r[1], r[2], r[0], r[1], r[2]], [Brain::Manual, Brain::Manual], s, Rules::default()).run();
            g.score()[0] - g.score()[1]
        })
        .collect();
    let m = d.iter().sum::<f64>() / 240.;
    let sd = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 239.).sqrt();
    println!("red minus blue {m:.2}, sd {sd:.1}");
    assert!(m.abs() < 3. * sd / 240f64.sqrt())
}
#[test]
fn sought_fouls_do_not_pay_and_auto_line_does() {
    for s in 0..2 {
        // (time step, shadowing, expected points to the touched side)
        for (tick, shadow, want) in [(1000, true, 0.), (1000, false, 10.), (100, false, 30.)] {
            let mut g = empty(50.);
            g.tick = tick;
            for b in &mut g.bots {
                b.stop_for_test()
            }
            // The touched robot stands in its dunk zone. In AUTO the other robot is also across the line.
            let touched = s * 3;
            let other = 3 - s * 3;
            g.bots[touched].b.p = w(s, DOCK[2]);
            g.bots[other].b.p = w(s, v(14.34, 5.25));
            for (k, i) in [touched + 1, touched + 2, other + 1, other + 2].into_iter().enumerate() {
                g.bots[i].b.p = v(6. + 1.5 * k as f64, 2.5)
            }
            if shadow {
                g.bots[touched].job = Job { act: SHADOW, id: other, p: V::ZERO }
            }
            g.step();
            assert_eq!(g.stats[s].foul, want)
        }
    }
}
#[test]
fn cleared_basketballs_must_return_in_30_seconds() {
    for s in 0..2 {
        let mut g = empty(50.);
        g.tick = 1000;
        g.balls[0].at = At::Hoop(s, 0);
        g.clear_stacks(s, s);
        assert!(matches!(g.balls[0].at, At::Human(to, _, d) if to == 1 - s && (d - 80.).abs() < 1e-9));
        g.balls[1].at = At::Human(1 - s, 0., 49.9);
        g.step();
        assert_eq!(g.score()[s], 10., "one foul for one late basketball");
        g.step();
        assert_eq!(g.score()[s], 10.)
    }
}
