//! Expected outcomes from the manual, for both colours.
use sim_core::{V, discovery::Policy, v};
use trial::decide::{Brain, FEATURES, candidates};
use trial::field::*;
use trial::study::{ROSTER, lineup, margin, mean_ci, seeds};
use trial::world::*;

const MANUAL: Brain = Brain::Manual { passes: true };
fn new(seed: u32) -> World<'static> {
    World::new(lineup(seed), seed, Physics::default())
}
fn tick(t: f64) -> usize {
    (t / DT).round() as usize
}
/// A policy with fixed preferences: only the bias of each action differs.
fn prefer(list: &[(u8, f64)]) -> Brain {
    steady(list, 0.)
}
/// The same with a liking for the present job (feature 17).
fn steady(list: &[(u8, f64)], stay: f64) -> Brain {
    let mut j = serde_json::to_value(Policy::new(ACTIONS, FEATURES)).unwrap();
    for &(a, w) in list {
        j["weights"][a as usize * (3 * FEATURES + 5)] = w.into();
        j["weights"][a as usize * (3 * FEATURES + 5) + 18] = stay.into()
    }
    let p: Policy = serde_json::from_value(j).unwrap();
    assert!(p.validate(ACTIONS, FEATURES));
    Brain::Learned(p, 0)
}

#[test]
fn hub_clock() {
    for win in 0..2 {
        let lose = 1 - win;
        for s in 0..2 {
            assert!(active(s, win, 5.) && active(s, win, 32.9) && active(s, win, 133.) && active(s, win, 162.9));
        }
        // Shift 1 belongs to the alliance that scored less in AUTO.
        for (t, w) in [(33., false), (57.9, false), (58., true), (82.9, true), (83., false), (108., true), (132.9, true)] {
            assert_eq!(active(win, win, t), w, "{t}");
            assert_eq!(active(lose, win, t), !w, "{t}");
        }
        // Three seconds of grace after the light goes out, none before it comes on.
        assert!(counts(win, win, 35.9) && !counts(win, win, 36.1) && !counts(win, win, 57.9) && counts(win, win, 58.));
        assert!(counts(lose, win, 60.9) && !counts(lose, win, 61.1));
        assert!(counts(win, win, 165.9) && !counts(win, win, 166.));
        assert_eq!(until_change(win, win, 25.), 8.);
        assert_eq!(until_change(lose, win, 25.), 33.);
        // Shift 4 and endgame join.
        assert_eq!(until_change(win, win, 108.), 55.);
        assert_eq!(until_change(lose, win, 108.), 25.);
    }
}

#[test]
fn field_turns() {
    for tall in [false, true] {
        for k in 0..400 {
            let p = v((k % 20) as f64 * 0.8 + 0.6, (k / 20) as f64 * 0.36 + 0.5);
            assert_eq!(clear(p, R, tall), clear(rel(1, p), R, tall));
        }
        // Trenches only for low robots, bumps for all.
        for x in [HUB.x, W - HUB.x] {
            assert_eq!(clear(v(x, 0.64), R, tall), !tall);
            assert!(clear(v(x, 2.51), R, tall) && !clear(v(x, 4.), R, tall));
        }
    }
    for k in 0..CELLS {
        assert_eq!(cell(rel(1, cell_center(k))), flip_cell(k));
    }
    // Red depot high, red outpost low (figure 6-2). Blue the opposite.
    let w = new(1);
    let depot = |hi: bool, x: fn(f64) -> bool| w.balls.iter().filter(|b| b.st == St::Floor && x(b.p.x) && (b.p.y > H / 2.) == hi).count();
    assert_eq!((depot(true, |x| x < 1.), depot(false, |x| x < 1.)), (24, 0));
    assert_eq!((depot(true, |x| x > W - 1.), depot(false, |x| x > W - 1.)), (0, 24));
}

#[test]
fn whole_matches_stay_legal() {
    let zero = Brain::Learned(Policy::new(ACTIONS, FEATURES), 0);
    for seed in 0..12 {
        let mut w = new(seed);
        let b = if seed % 2 == 0 { [&MANUAL, &zero] } else { [&zero, &MANUAL] };
        for k in 0..tick(FINAL) {
            let before: Vec<St> = w.balls.iter().map(|b| b.st).collect();
            w.step(k, b);
            // Every fuel exists once.
            assert_eq!(w.balls.len(), 504);
            for (i, r) in w.bots.iter().enumerate() {
                assert!(r.load.len() <= w.hw[i].hopper);
                assert!(r.load.iter().all(|&id| w.balls[id as usize].st == St::Held(i as u8)));
                if w.t < AUTO_END {
                    assert!(rel(i / 3, r.b.p).x - R < W / 2., "G403");
                }
                if r.b.docked == false {
                    assert!(clear(r.b.p, R - 0.06, w.hw[i].tall), "{i} in a wall at {:?}", r.b.p);
                }
            }
            let held = w.balls.iter().filter(|b| matches!(b.st, St::Held(_))).count();
            assert_eq!(held, w.bots.iter().map(|b| b.load.len()).sum::<usize>());
            for (b, old) in w.balls.iter().zip(before) {
                if let (St::Held(i), St::Air { kind: Kind::Hit { side, .. }, .. }) = (old, b.st) {
                    assert_eq!(side, i / 3);
                    assert!(rel(side as usize, b.p).x - R < LINE, "G407");
                }
            }
        }
        w.finish();
        for s in 0..2 {
            let x = &w.stats[s];
            assert_eq!(
                w.score[s] as u32,
                x.fuel_auto + x.fuel_transition + x.fuel_shifts + x.fuel_endgame + x.tower + x.tower_auto + x.fouls_drawn
            );
        }
    }
}

#[test]
fn recording_changes_nothing() {
    for seed in [3, 4] {
        let run = |r| play(lineup(seed), seed, [&MANUAL, &MANUAL], &Physics::default(), r).score;
        assert_eq!(run(false), run(true));
    }
}

#[test]
fn colours_are_fair() {
    let p = Physics::default();
    for (name, brain) in [("manual", MANUAL), ("zero", prefer(&[]))] {
        let v: Vec<f64> = seeds(77, 60)
            .iter()
            .map(|&s| {
                let l = lineup(s);
                let w = play([l[0], l[1], l[2], l[0], l[1], l[2]], s, [&brain, &brain], &p, false);
                (w.score[0] - w.score[1]) as f64
            })
            .collect();
        let (m, ci) = mean_ci(&v);
        assert!(m.abs() < 1.8 * ci, "{name}: red leads by {m} +- {ci}");
    }
    assert_eq!(margin(&MANUAL, &MANUAL, 5, &p), 0.);
}

#[test]
fn auto_order_and_dead_fuel() {
    for side in 0..2 {
        // Only `side` shoots in AUTO, so its hub is dark in shift 1. It shoots on and earns nothing after the grace.
        let shoot = prefer(&[(SWEEP_SCORE, 4.), (SCORE, 5.), (OUTPOST, 6.)]);
        let rest = prefer(&[(STAGE, 5.), (KEEP, 5.)]);
        let mut w = new(8);
        let b = if side == 0 { [&shoot, &rest] } else { [&rest, &shoot] };
        let mut at36 = 0;
        for k in 0..tick(57.) {
            w.step(k, b);
            if k == tick(36.) {
                at36 = w.score[side]
            }
        }
        assert_eq!(w.winner, side);
        assert!(at36 > 10);
        assert_eq!(w.score[side], at36);
        assert!(w.stats[side].fuel_dead > 0);
    }
}

/// Puts the robots of a fresh world in far places where nothing happens by itself.
fn quiet(t: f64, seed: u32) -> World<'static> {
    let mut w = new(seed);
    let rest = prefer(&[(STAGE, 5.), (KEEP, 5.)]);
    for k in 0..tick(t) {
        w.step(k, [&rest, &rest]);
    }
    w
}

#[test]
fn tower_points() {
    let climber = &ROSTER[8];
    for side in 0..2 {
        for level in 1..=3u8 {
            let mut w = quiet(23., 2);
            w.hw[side * 3] = climber;
            w.bots[side * 3].tower = Tower::On { level, slot: 0 };
            w.finish();
            assert_eq!((w.stats[side].tower, w.stats[1 - side].tower), (level as u32 * 10, 0));
        }
        // Cut off by the buzzer on the way to L3: the last stage passed counts.
        for (spent, points) in [(2.9, 0), (3.1, 10), (7.1, 20), (11.9, 20)] {
            let mut w = quiet(23., 2);
            w.hw[side * 3] = climber;
            w.bots[side * 3].tower = Tower::Going { from: END - spent, start: 0, level: 3, slot: 0 };
            w.finish();
            assert_eq!(w.stats[side].tower, points, "{spent}");
        }
        // Three robots on L1 in AUTO: only two are paid 15.
        let mut w = quiet(19., 2);
        for i in side * 3..side * 3 + 3 {
            w.bots[i].tower = Tower::On { level: 1, slot: (i % 3) as u8 };
            w.bots[i].choice = Choice { action: CLIMB, target: 1 };
        }
        for i in 0..6 {
            (w.bots[i].decide, w.bots[i].done) = (99., false);
        }
        let rest = prefer(&[(STAGE, 5.), (KEEP, 5.)]);
        for k in tick(19.)..=tick(23.) {
            w.step(k, [&rest, &rest]);
        }
        assert_eq!((w.stats[side].tower_auto, w.stats[1 - side].tower_auto), (30, 0));
    }
}

#[test]
fn climbs_from_the_floor() {
    // Without a liking for the level it is on, it would change level after 6 s.
    let up = steady(&[(CLIMB, 5.)], 1.);
    let w = play(lineup(4), 4, [&up, &MANUAL], &Physics::default(), false);
    assert!(w.stats[0].tower >= 20 && w.stats[0].tower_auto >= 15, "{:?}", w.stats[0]);
}

#[test]
fn contact_fouls() {
    let rest = prefer(&[(STAGE, 5.), (KEEP, 5.)]);
    for by in 0..2 {
        // G420, just before and inside the last 30 s, robot off the ground.
        for (t, foul) in [(132.5, 0), (134., 15)] {
            let mut w = quiet(24., 6);
            let (a, c) = (by * 3, (1 - by) * 3);
            w.bots[c].tower = Tower::On { level: 1, slot: 0 };
            w.bots[c].choice = Choice { action: CLIMB, target: 1 };
            let p = World::slot_place(1 - by, 0);
            w.bots[c].b.p = p;
            w.bots[a].b.p = p + rel_dir(1 - by, v(2. * R - 0.2, 0.));
            w.bots[a].b.vel = V::ZERO;
            for i in 0..6 {
                (w.bots[i].decide, w.bots[i].done) = (999., false);
            }
            w.step(tick(t), [&rest, &rest]);
            assert_eq!(w.stats[1 - by].fouls_drawn, foul);
            assert_eq!(w.level(c), if foul > 0 { 3 } else { 1 });
        }
        // G418: held against the guardrail. 5 after 3 s, 15 more after 6 s.
        let mut w = quiet(24., 6);
        let (a, c) = (by * 3 + 2, (1 - by) * 3);
        let stay = w.bots.each_ref().map(|b| b.b.p);
        for i in 0..6 {
            (w.bots[i].decide, w.bots[i].done) = (999., false);
        }
        w.bots[a].choice = Choice { action: MARK, target: 0 };
        let mut seen = vec![];
        for k in 0..70 {
            for i in 0..6 {
                w.bots[i].b.p = stay[i];
                w.bots[i].b.vel = V::ZERO;
            }
            // Weak drive, so that being held shows as no movement.
            w.bots[c].b.accel = 1.;
            w.bots[c].b.p = v(8., R);
            w.bots[a].b.p = v(8., 3. * R - 0.03);
            w.bots[c].choice = Choice { action: SCORE, target: 0 };
            w.step(tick(24.) + k, [&rest, &rest]);
            seen.push(w.stats[1 - by].fouls_drawn);
        }
        assert_eq!((seen[28], seen[40], seen[68]), (0, 5, 20), "{seen:?}");
    }
}

#[test]
fn both_sides_of_a_cutoff_are_open() {
    // The same legal state: own hub dark, robot loaded, 125 s left. All these must be on the list.
    let mut w = quiet(36., 8);
    let side = w.winner;
    let i = side * 3;
    assert!(!w.active(side) && !w.bots[i].load.is_empty());
    let has = |w: &World, a: u8| candidates(w, i).iter().any(|c| c.action == a);
    for a in [COLLECT, SCORE, SWEEP_SCORE, SWEEP_PASS, PASS, STAGE, MARK, BLOCK, CLIMB, OUTPOST] {
        assert!(has(&w, a), "{}", NAMES[a as usize]);
        // And a policy that wants it gets it.
        let want = prefer(&[(a, 5.)]);
        let mut rng = sim_core::Random(1);
        let c = trial::decide::choose(&w, i, &candidates(&w, i), &want, &mut rng);
        assert_eq!(c.action, a);
    }
    // Rules do remove: no marking in AUTO, no second robot on the matching passage.
    let fresh = new(8);
    assert!(!has(&fresh, MARK) && !has(&fresh, BLOCK));
    w.bots[i + 1].choice = Choice { action: BLOCK, target: 1 };
    assert!(!candidates(&w, i).iter().any(|c| c.action == BLOCK && c.target == 2));
}

#[test]
fn opponents_keep_their_secrets() {
    let mut w = quiet(40., 3);
    let before = candidates(&w, 0);
    for j in 3..6 {
        w.bots[j].choice = Choice { action: PASS, target: 3 };
        w.bots[j].b.goal = Some(v(1., 1.));
        w.bots[j].decide = 0.;
    }
    let after = candidates(&w, 0);
    assert_eq!(before.len(), after.len());
    assert!(before.iter().zip(&after).all(|(a, b)| a.x == b.x && a.action == b.action && a.target == b.target));
    assert!(before.iter().all(|c| c.x.iter().all(|x| x.is_finite() && x.abs() <= 1.)));
}

#[test]
fn deeds_agree_with_the_match() {
    let (pass, up) = (Brain::Forced(PASS), Brain::Forced(CLIMB));
    let mut sum = [0; 4];
    for (seed, brains) in [(630_021, [&pass, &MANUAL]), (630_022, [&up, &pass]), (630_023, [&MANUAL, &MANUAL])] {
        let w = play(lineup(seed), seed, brains, &Physics::default(), false);
        for side in 0..2 {
            let (s, d) = (&w.stats[side], &w.deeds[side]);
            assert_eq!(d.passes_to.iter().sum::<u32>(), s.passes);
            assert!(d.pass_collected <= s.passes && d.pickups <= s.got_own + s.got_neutral + s.got_opponent);
            // Fuel leaves no faster than the quickest shooter passes, and comes in no faster than the intake.
            assert!(s.passes as f64 <= d.pass_seconds * 14. * 1.1 * 0.85 + 30. && d.pickups as f64 <= d.pickup_seconds * 12. + 60.);
            assert!((0..3).all(|k| d.climb_successes[k] <= d.climb_attempts[k]));
            let points: u32 = (0..3).map(|k| d.final_levels[k] * 10 * (k as u32 + 1)).sum();
            assert_eq!(points, s.tower);
            sum[0] += d.pass_collected;
            sum[1] += d.climb_successes.iter().sum::<u32>();
            sum[2] += d.pickups;
            sum[3] += s.passes_scored;
        }
    }
    assert!(sum.iter().all(|&n| n > 0), "{sum:?}")
}

#[test]
fn passes_and_human_moves_have_effects() {
    let pass = prefer(&[(SWEEP_PASS, 5.), (DUMP, 5.)]);
    let w = play(lineup(9), 9, [&pass, &MANUAL], &Physics::default(), false);
    assert!(w.stats[0].passes > 100, "{}", w.stats[0].passes);
    assert_eq!(w.balls.iter().filter(|b| b.st == St::Chute(0)).count(), 0);
    let throw = prefer(&[(THROW, 5.), (STAGE, 5.)]);
    let w = play(lineup(9), 9, [&throw, &MANUAL], &Physics::default(), false);
    assert!((2..=16).contains(&w.stats[0].fuel_human), "{}", w.stats[0].fuel_human);
}
