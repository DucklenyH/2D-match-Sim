use crate::{ROSTER, control::*, draft, field::*, world::*};
use sim_core::{V, discovery::Policy, v};

const TELE: usize = AUTO + GAP + 200;
fn zero() -> Control {
    Control::learned(&Policy::new(ACTIONS, FEATURES))
}
fn world<'a>(c: &'a Control, seed: u32) -> World<'a> {
    World::new(draft(seed).map(|k| &ROSTER[k]), [c, c], seed, false)
}
#[test]
fn field_is_open_and_mirrored() {
    for tall in 0..2 {
        let f = &maps()[tall].field;
        for s in 0..2 {
            let all = NEAR.iter().chain(&FAR).chain(&STARTS).chain(&BLOCKS).chain(&WAITS).copied()
                .chain([AMP, source_lane(0), source_lane(1)])
                .chain((0..6).map(|k| climb_place(k / 2, k % 2)));
            for p in all {
                assert!(f.clear(own(s, p), R - 0.01), "tall {tall} side {s} {p:?}");
            }
        }
    }
    assert!(STARTS.iter().all(|p| p.x + R <= START_X));
    assert!(!STARTS.iter().any(|&p| in_amp(p)));
    assert!(in_source(source_lane(0)) && in_source(source_lane(1)) && in_amp(AMP));
    assert!(on_podium(FAR[0]) && !on_podium(FAR[1]));
    assert!((0..6).all(|k| on_stage_zone(climb_place(k / 2, k % 2))));
    assert!(!on_stage_zone(v(2.0, 4.1)) && on_stage_zone(CORE));
    // Tall robots go round the stage, low ones under it.
    assert!(!maps()[1].field.clear(CORE, R) && maps()[0].field.clear(CORE, R));
}
#[test]
fn notes_are_conserved_and_runs_repeat() {
    for c in [zero(), Control::Manual(Style::Cycle), Control::Manual(Style::Relay)] {
        for seed in 0..6 {
            let mut a = world(&c, seed);
            while a.tick < TICKS {
                a.step();
                // A failed feed still puts one note on the carpet.
                assert_eq!(a.count(), 107);
                let held = a.bots.iter().filter(|b| b.note.is_some()).count();
                assert_eq!(held, a.notes.iter().filter(|n| matches!(n, Note::Held(_))).count());
                assert!(a.bots.iter().all(|b| b.b.p.x.is_finite() && b.b.p.x > 0. && b.b.p.x < L));
            }
            let mut b = world(&c, seed);
            b.play();
            let mut d = World::new(draft(seed).map(|k| &ROSTER[k]), [&c, &c], seed, true);
            d.play();
            assert_eq!(b.score(), d.score());
        }
    }
}
/// Notes of a pass rest at the same mean place with roll, spread along the way. One that meets a robot ends beside it.
#[test]
fn passed_notes_roll_and_bounce() {
    let c = zero();
    let land = |landing: [f64; 2], robot: V, seed: u32| {
        let mut w = world(&c, seed);
        w.landing = landing;
        for (i, b) in w.bots.iter_mut().enumerate() { b.b.p = v(15., 1. + i as f64) }
        w.bots[3].b.p = robot;
        let (from, aim) = (v(9., 4.), v(4., 4.));
        w.notes[0] = Note::Pass { t: 0., to: aim, aim };
        w.passer[0] = Some(0);
        w.stats.passes.push(Pass { by: 0, note: 0, spot: 0, aim, from, landed: None, got: None });
        w.flights_only();
        let Note::Floor(p) = w.notes[0] else { panic!() };
        assert_eq!(w.stats.passes[0].landed, Some(p));
        p
    };
    let away = v(12., 7.);
    assert_eq!(land([0., 0.], v(4., 4.), 1), v(4., 4.), "off: nothing moves");
    let all: Vec<V> = (1..400).map(|s| land([1., 1.], away, s)).collect();
    let mean = all.iter().fold(V::ZERO, |a, b| a + *b) * (1. / all.len() as f64);
    assert!(mean.dist(v(4., 4.)) < 0.1 && all.iter().all(|p| (p.x - 4.).abs() <= 1. && (p.y - 4.).abs() <= 0.4), "{mean:?}");
    assert!(all.iter().any(|p| p.x < 3.2) && all.iter().any(|p| p.x > 4.8));
    // A robot short of the aim, in the way of the roll. The note stays on the side it came from.
    for s in 1..100 {
        let p = land([1., 1.], v(4.8, 4.), s);
        assert!(p.dist(v(4.8, 4.)) > R + 0.5 && p.x > 4.8 - 1e-9, "{p:?}")
    }
    let name = crate::coach_cli::physics_name(&Physics { roll: 0.5, bounce: 1., ..Physics::NORMAL });
    assert_eq!(name, "bounce=1.0 roll=0.5");
    assert!(!serde_json::to_string(&Physics::NORMAL).unwrap().contains("roll"));
}
fn ready<'a>(c: &'a Control, tick: usize) -> World<'a> {
    let mut w = world(c, 3);
    w.set_clock(tick);
    for b in &mut w.bots {
        b.job = None
    }
    // Keep the others apart.
    for i in 0..6 {
        w.bots[i].b.p = v(2. + 2.5 * i as f64, 1.4)
    }
    w
}
#[test]
fn speaker_values_and_amplification_limits() {
    let c = zero();
    for side in 0..2 {
        // AUTO shot still in the air scores the AUTO value; TELEOP 2; amplified 5 for four notes only.
        for (tick, amp, auto, cat, worth) in [(AUTO - 1, false, true, 1, 5.), (TELE, false, false, 4, 2.), (TELE, true, false, 5, 5.)] {
            let mut w = ready(&c, tick);
            if amp {
                w.amp_end[side] = w.t() + 10.;
                w.amp_left[side] = 4;
            }
            for k in 0..5 {
                let at = w.t() + 0.01;
                w.notes[k] = Note::Shot { side, t: at, good: true, auto, amped: w.amplified(side, at), from: own(side, NEAR[0]) };
            }
            w.step();
            w.step();
            let p = w.stats.points[side];
            if amp {
                assert_eq!((p[5], p[4]), (20., 2.), "fifth note is ordinary");
            } else {
                assert_eq!(p[cat], worth * 5.);
            }
            assert_eq!(w.stats.points[1 - side][1..].iter().sum::<f64>(), 0.);
        }
        let mut w = ready(&c, TELE);
        w.amp_end[side] = w.t() + 10.;
        w.amp_left[side] = 4;
        assert!(w.amplified(side, w.t() + 9.99) && !w.amplified(side, w.t() + 10.01));
    }
}
#[test]
fn successful_trap_scores_five_and_consumes_the_note() {
    let c = zero();
    for side in 0..2 {
        let mut w = ready(&c, TICKS - 2);
        let i = side * 3;
        let b = &mut w.bots[i];
        b.s.climb.1 = 1.;
        b.s.trap = 1.;
        let note = b.note.unwrap();
        b.b.p = own(side, climb_place(0, 0));
        b.job = Some(Job { act: TRAP, target: 0, p: b.b.p, aux: b.b.p,
            prob: 1., left: 0., working: true, since: 0. });
        w.step();
        assert!(w.traps[side][0]);
        assert!(w.bots[i].note.is_none());
        assert!(matches!(w.notes[note], Note::Scored));
        assert_eq!(w.stats.points[side][10], 5.);
        assert_eq!(w.stats.points[1 - side][10], 0.);
    }
}

#[test]
fn stage_points() {
    let c = zero();
    for side in 0..2 {
        let mut w = ready(&c, TICKS);
        let o = side * 3;
        w.bots[o].stage = Some((1, 0));
        w.bots[o + 1].stage = Some((1, 1));
        w.bots[o + 2].b.p = own(side, climb_place(0, 0));
        for k in 0..3 {
            w.bots[(1 - side) * 3 + k].b.p = v(8.27, 1. + 2. * k as f64)
        }
        w.lit[side][1] = true;
        w.stage();
        let p = w.stats.points[side];
        assert_eq!((p[6], p[7], p[8], p[9]), (1., 0., 8., 2.));
        assert_eq!(w.stats.points[1 - side].iter().sum::<f64>(), 0.);
    }
}
#[test]
fn contact_fouls_for_both_colours() {
    let c = zero();
    let end = TICKS - 300; // 15 s left
    for (o, w_) in [(0, 3), (3, 0)] {
        let side = w_ / 3;
        // (clock, offender, victim, points) in the victim's frame, with adjacent legal cases.
        for (tick, a, b, n) in [
            (TELE, v(8., 1.5), v(8.8, 1.5), 0.),
            (TELE, source_lane(0) - v(0.85, 0.), source_lane(0), 5.),
            (TELE, v(12.5, 1.5), v(13.3, 1.5), 0.),
            (TELE, v(2.7, 7.6), AMP, 5.),
            (TELE, v(2.68, 3.25), FAR[0], 5.),
            (end, v(1.8, 4.105), v(2.5, 4.105), 0.),
            (end, v(6.6, 4.1), v(7.4, 4.1), 0.),
            (end, v(6.2, 4.1), v(7.0, 4.1), 10.),
            (TICKS - 402, v(6.2, 4.1), v(7.0, 4.1), 0.),
            (200, v(8.0, 1.5), v(7.2, 1.5), 0.),
            (200, v(7.0, 1.5), v(7.8, 1.5), 5.),
        ] {
            let mut w = ready(&c, tick);
            for i in 0..6 {
                w.bots[i].b.p = own(side, v(6.2 + 1.2 * i as f64, 7.0))
            }
            w.force_contact(o, w_, a, b);
            assert_eq!(w.stats.points[side][11], n, "tick {tick} {a:?} {b:?}");
            assert_eq!(w.stats.points[1 - side][11], 0.);
            w.force_contact(o, w_, a, b);
            assert_eq!(w.stats.points[side][11], n, "one touch is one foul");
        }
    }
}
#[test]
fn legal_choices() {
    let c = zero();
    for side in 0..2 {
        let i = side * 3;
        let mut w = ready(&c, 100);
        let has = |w: &World, a: usize| w.options(i).iter().any(|k| k.act == a);
        assert!(!has(&w, SOURCE) && !has(&w, DEFEND) && !has(&w, CLIMB));
        w.set_clock(TELE);
        assert!(has(&w, DEFEND) && has(&w, CLIMB) && has(&w, WAIT) && has(&w, NEAR_) && has(&w, PASS));
        // G414: with a bumper in the far wing no pass may start here into our wing.
        w.bots[i].b.p = own(side, v(12., 2.));
        for k in w.options(i) {
            if k.act == PASS {
                let from = own(side, k.p).x;
                assert!(k.target >= 2 || from + R < L - WING, "{k:?}");
            }
        }
        assert!(!w.may_enter_wing(side, own(side, v(L - WING - R + 0.01, 2.))));
        assert!(w.may_enter_wing(side, own(side, v(L - WING - R - 0.01, 2.))));
        let n = w.bots[i].note.take().unwrap();
        w.notes[n] = Note::Scored;
        assert!(has(&w, SOURCE) && has(&w, PICK) && !has(&w, NEAR_) && !has(&w, TRAP));
        w.set_clock(100);
        assert!(w.options(i).iter().all(|k| k.act != PICK || own(side, k.aux).x <= L - WING), "G405");
        assert!(w.may_enter_wing(side, own(side, v(WING + R - 0.01, 2.))));
        assert!(!w.may_enter_wing(side, own(side, v(WING + R + 0.01, 2.))));
    }
}
/// Every robot job can be carried out from start to finish when it is the only preference.
#[test]
fn each_action_works() {
    let mut done = [0; ACTIONS];
    for a in [PICK, SOURCE, NEAR_, FAR_, AMP_, PASS, DEFEND, BLOCK, CLIMB, TRAP, WAIT, PARK] {
        let mut json = serde_json::to_value(Policy::new(ACTIONS, FEATURES)).unwrap();
        let width = 3 * FEATURES + 5;
        json["weights"][a * width] = 4.0.into();
        for b in [PICK, SOURCE] {
            if b != a { json["weights"][b * width] = 2.0.into() }
        }
        let c = Control::learned(&serde_json::from_value(json).unwrap());
        for seed in 0..4 {
            let mut w = world(&c, seed);
            w.play();
            for s in 0..2 {
                done[a] += w.stats.hit[s][a]
            }
        }
        assert!(done[a] > 0, "{} never completed", NAMES[a]);
    }
}
/// Identical trios and one controller: neither colour is favoured.
#[test]
fn colours_are_fair() {
    let c = Control::Manual(Style::Cycle);
    let n = 120;
    let m: Vec<f64> = (0..n).map(|s| {
        let d = draft(s);
        let mut w = World::new([d[0], d[1], d[2], d[0], d[1], d[2]].map(|k| &ROSTER[k]), [&c, &c], s, false);
        w.play();
        w.score()[0] - w.score()[1]
    }).collect();
    let mean = m.iter().sum::<f64>() / n as f64;
    let sd = (m.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
    println!("colour bias {mean:.2} se {:.2}", sd / (n as f64).sqrt());
    assert!(mean.abs() < 3. * sd / (n as f64).sqrt());
}
/// A blocked robot gives up within about a second instead of queueing for ever.
#[test]
fn nobody_stays_stuck() {
    for c in [zero(), Control::Manual(Style::Cycle), Control::Manual(Style::Relay)] {
        for seed in 0..15 {
            let mut w = world(&c, seed);
            w.play();
            assert!(w.stats.longest < 6., "seed {seed}: {:.1}s", w.stats.longest);
        }
    }
}
/// The slower midfield: estimates, top speeds, and that it is off by default. Physics are read once per process, so the
/// test runs itself again with the slowdown on.
#[test]
fn midfield_slowdown() {
    let normal = Physics::NORMAL.mid_slow;
    let (s, a) = (4.5, 5.);
    for (p, q) in [(v(1., 2.), v(15., 3.)), (v(7., 2.), v(9., 2.)), (v(1., 1.), v(4., 7.)), (v(5.8, 2.), v(5.9, 2.)), (v(8., 1.), v(8., 7.)), (v(3., 1.), v(3., 1.))] {
        let d = p.dist(q);
        let plain = if d < s * s / a { 2. * (d / a).sqrt() } else { d / s + s / a };
        assert!((slowed(s, a, p, q, 1.) - plain).abs() < 1e-9);
        let (t, back) = (slowed(s, a, p, q, 0.6), slowed(s, a, q, p, 0.6));
        assert!((t - back).abs() < 1e-9 && t >= plain - 1e-9 && t <= plain / 0.6 + 1e-9, "{p:?} {q:?} {plain} {t}");
        if p.x.max(q.x) < WING { assert!((t - plain).abs() < 1e-9) }
    }
    // Far inside the midfield it is a robot with that top speed.
    let d = v(6., 1.).dist(v(10., 7.));
    assert!((slowed(s, a, v(6., 1.), v(10., 7.), 0.6) - (d / 2.7 + 2.7 / a)).abs() < 1e-9);

    let mid = physics().mid_slow;
    let c = Control::Manual(Style::Cycle);
    // Time taken by undisturbed drives across the field, over the estimate at their start.
    let (mut ratio, mut n, mut over, mut fast) = (0., 0., 0f64, 0f64);
    for seed in 0..12 {
        let mut w = world(&c, seed);
        let mut from: [Option<(f64, f64)>; 6] = [None; 6];
        let mut inside = [0; 6];
        while w.tick < TICKS {
            w.step();
            for i in 0..6 {
                let b = &w.bots[i];
                inside[i] = if midfield(b.b.p) { inside[i] + 1 } else { 0 };
                let share = b.b.vel.len() / b.s.speed;
                // Braking takes up to 0.7 seconds.
                if inside[i] > 14 && !b.touched { over = over.max(share) }
                if inside[i] == 0 { fast = fast.max(share) }
                match b.job {
                    Some(j) if j.act == SOURCE && !j.working => {
                        if from[i].is_none_or(|f| f.0 != j.since) && w.t() - j.since < 0.1 { from[i] = Some((j.since, w.travel(i, j.p))) }
                    }
                    Some(j) if j.act == SOURCE => if let Some((t, e)) = from[i].take() && e > 3. {
                        ratio += (w.t() - t) / e;
                        n += 1.
                    },
                    _ => from[i] = None,
                }
            }
        }
    }
    println!("midfield {mid}: {n} drives, time over estimate {:.3}, fastest share of top speed {over:.2} inside, {fast:.2} outside", ratio / n);
    assert!(n > 50. && fast > 0.95);
    assert!((0.95..1.25).contains(&(ratio / n)), "the estimate does not fit the drive");
    assert!(over <= mid + 0.05 && over > mid - 0.05);
    if mid == normal {
        let run = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "tests::midfield_slowdown", "--nocapture"])
            .env("TRIAL_MID_SLOW", "0.6").output().unwrap();
        let text = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && text.contains("midfield 0.6:"), "{text}{}", String::from_utf8_lossy(&run.stderr));
        println!("{}", text.lines().find(|l| l.contains("midfield 0.6:")).unwrap())
    }
}
/// `TRIAL_ALL_AMP`: S5 and T7 get the added amp on either side, nobody else changes, and they use it. Physics are read
/// once per process, so the test runs itself again with the option on.
#[test]
fn added_amps() {
    use crate::{ADDED_AMP, coach, joint};
    let on = physics().all_amp;
    let without = |name: &str| name.starts_with("S5") || name.starts_with("T7");
    let c = zero();
    let mut same = 0xcbf2_9ce4_8422_2325u64;
    // Every robot in every place of both sides.
    for k in 0..10 {
        let mut w = World::new(std::array::from_fn(|i| &ROSTER[(k + i) % 10]), [&c, &c], 610_000 + k as u32, false);
        w.set_clock(TELE);
        for i in 0..6 {
            let spec = &ROSTER[(k + i) % 10];
            let b = &w.bots[i];
            let added = on && without(spec.name);
            let amp = if added { ADDED_AMP } else { spec.amp };
            assert_eq!((b.s.amp, b.rated.amp), (amp, amp), "{}", spec.name);
            assert_eq!(spec.amp.1 == 0., without(spec.name));
            let plain = |s: &crate::Spec| serde_json::to_string(&crate::Spec { amp: (0., 0.), ..s.clone() }).unwrap();
            assert_eq!(plain(&b.rated), plain(spec), "only the amp may change");
            for x in plain(&b.s).bytes() { same = (same ^ x as u64).wrapping_mul(0x0100_0000_01b3) }
            let offer = w.options(i).into_iter().find(|o| o.act == AMP_);
            assert_eq!(offer.is_some(), amp.1 > 0., "{} side {}", spec.name, i / 3);
            // Both kinds of inputs show the mechanism, whatever the job.
            let see = if amp.1 > 0. { ((1.1 - amp.0) * 2.).clamp(-1., 1.) } else { -1. };
            for o in w.options(i) {
                assert_eq!((o.x[17], coach::inputs(&w, i, &o)[17], joint::single(&w, &o)[17]), (see, see, see), "{}", spec.name)
            }
            if let Some(o) = offer {
                assert_eq!((o.prob, o.p), (amp.1, own(i / 3, AMP)));
                assert!((o.time - w.travel(i, o.p) - amp.0).abs() < 1e-9);
                assert_eq!(coach::handling(AMP_, &b.rated), amp.0)
            }
        }
        // The pair rows see it too: with a weight on that input alone, each robot counts once per partner.
        let mut json = serde_json::to_value(Policy::new(joint::ROWS, joint::JOINT_WIDTH)).unwrap();
        for a in 0..KINDS { json["weights"][(KINDS + a) * (3 * joint::JOINT_WIDTH + 5) + 1 + KINDS + 23] = 1.into() }
        let p: Policy = serde_json::from_value(json).unwrap();
        for side in 0..2 {
            let team = w.actors(side);
            assert_eq!(team.len(), 3);
            let value = joint::search(&w, side, &team, &p, &mut sim_core::Random(1), joint::LIMIT).1;
            let expect: f64 = w.bots[side * 3..side * 3 + 3].iter().map(|b| if b.s.amp.1 > 0. { ((1.1 - b.s.amp.0) * 2.).clamp(-1., 1.) } else { -1. }).sum();
            assert!((value - 2. * expect).abs() < 1e-9, "{value} {expect}")
        }
    }
    // Whole matches: an amp lover, and a trained joint coach.
    let mut json = serde_json::to_value(Policy::new(ACTIONS, FEATURES)).unwrap();
    for (a, x) in [(AMP_, 4.), (PICK, 2.), (SOURCE, 2.)] { json["weights"][a * (3 * FEATURES + 5)] = x.into() }
    let lover = Control::learned(&serde_json::from_value(json).unwrap());
    let trained = crate::coach_cli::side(concat!(env!("CARGO_MANIFEST_DIR"), "/../../policies/warm/joint/s41.coach.json")).unwrap();
    for (name, c, least) in [("amp lover", &lover, 1), ("s41", &trained, 1)] {
        let mut scored = [[0; 2]; 10];
        for seed in 610_010..610_022 {
            let d = draft(seed);
            let mut w = World::new(d.map(|k| &ROSTER[k]), [c, c], seed, true);
            w.play();
            for (_, i, s) in w.trace.as_ref().unwrap() { scored[d[*i]][*i / 3] += (s == "  amp ok") as u32 }
        }
        println!("{name}, added amps {on}: notes by S5 {:?} and T7 {:?} on red and blue", scored[4], scored[6]);
        for k in [4, 6] { assert!(scored[k].iter().all(|n| if on { *n >= least } else { *n == 0 }), "{name} {scored:?}") }
    }
    println!("added amps {on}, rest {same:016x}");
    if !on {
        let run = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "tests::added_amps", "--nocapture"])
            .env("TRIAL_ALL_AMP", "1").output().unwrap();
        let text = String::from_utf8_lossy(&run.stdout);
        // Form on the day included, all else is the same in both processes.
        assert!(run.status.success() && text.contains(&format!("added amps true, rest {same:016x}")), "{text}{}", String::from_utf8_lossy(&run.stderr));
        println!("{text}")
    }
}
/// A robot on a chain is offered its place there and no trap, so leaving a chain never orders a climb.
#[test]
fn nobody_on_a_chain_is_offered_a_trap() {
    let c = zero();
    for side in 0..2 {
        let mut w = ready(&c, TICKS - 400);
        let i = side * 3;
        w.bots[i].s.trap = 1.;
        let climbs = |w: &World| w.list(i, true).iter().filter(|o| matches!(o.act, CLIMB | TRAP)).map(|o| (o.act, o.target)).collect::<Vec<_>>();
        assert!(w.bots[i].note.is_some() && climbs(&w).iter().filter(|o| o.0 == TRAP).count() == 6);
        w.bots[i].stage = Some((1, 0));
        assert_eq!(climbs(&w), [(CLIMB, 2)])
    }
}
/// The report's counters against the events themselves: notes watched step by step, the trace and the points.
#[test]
fn report_counts_real_events() {
    let mut json = serde_json::to_value(Policy::new(ACTIONS, FEATURES)).unwrap();
    for (a, x) in [(PASS, 4.), (AMP_, 3.5), (CLIMB, 1.), (TRAP, 1.5), (PICK, 2.), (SOURCE, 2.)] { json["weights"][a * (3 * FEATURES + 5)] = x.into() }
    let mixed = Control::learned(&serde_json::from_value(json).unwrap());
    // Carries its note to the amp or up the chain, and never passes.
    let Control::Learned { policy, .. } = &mixed else { unreachable!() };
    let climber = Control::Learned { policy: policy.clone(), no_action: 1 << PASS, no_input: 0 };
    let hanger = Control::Learned { policy: policy.clone(), no_action: 1 << PASS | 1 << AMP_, no_input: 0 };
    let (mut thrown, mut met, mut stolen, mut amps, mut traps, mut climbs) = (0, 0, 0, 0, 0, 0);
    for (n, (x, y)) in [(&mixed, &Control::Manual(Style::Relay)), (&Control::Manual(Style::Cycle), &mixed), (&climber, &mixed), (&hanger, &Control::Manual(Style::Cycle))].into_iter().enumerate() {
        let seed = 610_050 + n as u32;
        let mut w = World::new(draft(seed).map(|k| &ROSTER[k]), [x, y], seed, true);
        // (note, thrower, aim, place of rest, who picked it up)
        let mut seen: Vec<(usize, usize, V, Option<V>, Option<usize>)> = vec![];
        let mut before = w.notes.clone();
        let mut look = |w: &World| {
            for (k, now) in w.notes.iter().enumerate() {
                let old = before.get(k).copied().unwrap_or(Note::Unused);
                match (old, *now) {
                    (Note::Held(i), Note::Pass { aim, .. }) => seen.push((k, i, aim, None, None)),
                    (Note::Pass { .. }, Note::Floor(p)) => seen.iter_mut().rev().find(|s| s.0 == k).unwrap().3 = Some(p),
                    // Every note lying where a pass left it, when it is taken up.
                    (Note::Floor(p), Note::Held(i)) => if let Some(s) = seen.iter_mut().rev().find(|s| s.0 == k && s.3 == Some(p) && s.4.is_none()) { s.4 = Some(i) },
                    _ => {}
                }
            }
            before.clone_from(&w.notes)
        };
        while w.tick < TICKS { w.step(); look(&w) }
        // As `play` ends a match.
        for _ in 0..100 { w.flights_only(); look(&w) }
        let s = &w.stats;
        // Two throws in one tick are seen in another order, so note by note.
        let mut counted: Vec<_> = s.passes.iter().map(|p| (p.note, p.by, p.aim, p.landed, p.got)).collect();
        counted.sort_by_key(|p| p.0);
        seen.sort_by_key(|p| p.0);
        assert_eq!(counted, seen);
        for p in &s.passes {
            assert_eq!(p.aim, own(p.by / 3, LANDINGS[p.spot]));
            assert!(p.from.dist(w.bots[p.by].b.p).is_finite() && p.from.dist(p.aim) < 9.7)
        }
        let said = |i: usize, text: &str| w.trace.as_ref().unwrap().iter().filter(|(_, j, t)| *j == i && t == text).count() as u32;
        for side in 0..2 {
            let mine = || s.passes.iter().filter(move |p| p.by / 3 == side);
            assert_eq!(mine().count() as u32, s.done[side][PASS] - (side * 3..side * 3 + 3).map(|i| said(i, "  pass failed")).sum::<u32>());
            assert_eq!(s.pass_orders[side].iter().sum::<u32>(), s.chosen[side][PASS]);
            assert_eq!(mine().filter(|p| p.got.is_some_and(|i| i / 3 == side)).count() as u32, s.passes_got[side]);
            assert_eq!(mine().filter(|p| p.got.is_some_and(|i| i / 3 == side && i != p.by)).count() as u32, s.relays[side]);
            assert_eq!(mine().filter(|p| p.got.is_some_and(|i| i / 3 != side)).count() as u32, s.theft[1 - side]);
            let team = side * 3..side * 3 + 3;
            assert_eq!(team.clone().map(|i| s.amp[i][1]).sum::<u32>() as f64, s.points[side][3] + s.points[side][2] / 2.);
            assert_eq!(team.clone().map(|i| s.trap[i][1]).sum::<u32>() as f64, s.points[side][10] / 5.);
            for i in team {
                assert_eq!((said(i, "  amp ok"), said(i, "  amp ok") + said(i, "  amp failed") >= s.amp[i][0]), (s.amp[i][1], true));
                assert_eq!(said(i, "  climb ok") + said(i, "  trap ok"), s.climb[i][2]);
                assert!(s.climb[i][0] >= s.climb[i][1] && s.climb[i][1] >= s.climb[i][2] && s.climb[i][2] >= s.trap[i][0]);
                assert!(w.bots[i].stage.is_none() || s.climb[i][2] > 0);
                amps += s.amp[i][1]; traps += s.trap[i][0]; climbs += s.climb[i][2]
            }
            thrown += mine().count();
            met += s.relays[side];
            stolen += s.theft[side]
        }
    }
    println!("{thrown} passes, {met} relays, {stolen} stolen, {amps} in the amp, {climbs} climbs, {traps} traps tried");
    assert!(thrown > 20 && met > 0 && stolen > 0 && amps > 5 && climbs > 3 && traps > 0);
}
/// The coach's inputs and choices, midway through a match of two trained-looking policies.
mod coach_port {
    use super::*;
    use crate::coach::{self, *};
    fn busy<'a>(c: &'a Control, seed: u32, ticks: usize) -> World<'a> {
        let mut w = world(c, seed);
        while w.tick < ticks { w.step() }
        w
    }
    fn all(w: &World) -> Vec<f64> {
        (0..6).flat_map(|i| w.options(i).into_iter().flat_map(move |c| coach::inputs(w, i, &c))).collect()
    }
    #[test]
    fn founder_holds_and_spreads() {
        assert_eq!(founder(Habits::default()), Policy::new(ACTIONS, WIDTH));
        let c = Control::Manual(Style::Cycle);
        let mut w = busy(&c, 4, AUTO + GAP + 700);
        // Robot 0 has no job. Its partner is about to load at lane 0.
        for b in &mut w.bots { b.job = None }
        let at = own(0, source_lane(0));
        w.bots[0].b.p = at + v(-2., 1.);
        w.bots[1].b.p = at + v(-2., 1.);
        w.bots[0].note = None;
        w.bots[1].job = Some(Job { act: SOURCE, target: 0, p: at, aux: V::ZERO, prob: 1., left: 1., working: false, since: w.t() });
        let row = |w: &World, act: usize, target: usize| {
            let c = w.options(0).into_iter().find(|c| c.act == act && c.target == target).unwrap();
            coach::inputs(w, 0, &c)
        };
        assert!(row(&w, SOURCE, 0)[CROWDS] > 0.5 && row(&w, SOURCE, 0)[KEEPS] == 0.);
        assert_eq!(row(&w, PARK, 0)[CROWDS], 0.);
        // Far enough behind the partner, the place will be free again.
        w.bots[1].b.p = at;
        w.bots[0].b.p = own(0, v(1.5, 5.5));
        assert_eq!(row(&w, SOURCE, 0)[CROWDS], 0.);
        w.bots[0].job = w.bots[1].job;
        assert_eq!(row(&w, SOURCE, 0)[KEEPS], 1.);
        assert_eq!(row(&w, SOURCE, 1)[KEEPS], 0.);
        let p = founder(Habits { hold: 1., space: 2. });
        let x = row(&w, SOURCE, 0);
        assert!((p.score(SOURCE, &x) - 1. + 2. * x[CROWDS]).abs() < 1e-12);
        assert_eq!(p.score(HOLD, &x), 0.)
    }
    #[test]
    fn inputs_are_bounded_and_hide_form_and_opponents_plans() {
        let c = Control::Manual(Style::Cycle);
        for (seed, ticks) in [(1, 0), (2, 150), (3, AUTO + GAP + 500), (4, TICKS - 150)] {
            let mut w = busy(&c, seed, ticks);
            let before = all(&w);
            assert!(before.iter().all(|x| x.abs() <= 1.));
            // Options of side 0 only: the other side's own inputs may change.
            let mine = |w: &World| (0..3).flat_map(|i| w.options(i).into_iter().flat_map(move |c| coach::inputs(w, i, &c))).collect::<Vec<_>>();
            let red = mine(&w);
            for b in &mut w.bots {
                b.s.speed *= 1.07;
                b.s.aim *= 0.9;
                b.s.source *= 0.9
            }
            assert_eq!(red, mine(&w), "form leaks");
            for b in &mut w.bots[3..] {
                b.job = None;
                b.last = WAIT;
                b.rated = ROSTER[8].clone()
            }
            assert_eq!(red, mine(&w), "opponents' plans leak");
        }
    }
    /// Swap the colours of a whole position: the same choices look the same.
    #[test]
    fn inputs_mirror() {
        let c = Control::Manual(Style::Cycle);
        let d = draft(5);
        let make = |o: [usize; 6]| World::new(o.map(|k| &ROSTER[k]), [&c, &c], 5, false);
        let (a, b) = (make(d), make([d[3], d[4], d[5], d[0], d[1], d[2]]));
        for i in 0..3 {
            for (p, q) in a.options(i).iter().zip(&b.options(i + 3)) {
                let (x, y) = (coach::inputs(&a, i, p), coach::inputs(&b, i + 3, q));
                assert!(x.iter().zip(&y).all(|(x, y)| (x - y).abs() < 1e-9), "{} {x:?} {y:?}", NAMES[p.act]);
            }
        }
    }
}
/// Decisions for the whole alliance. The weights here are made up for the test and are never used in training.
mod joint_coach {
    use super::*;
    use crate::{coach::*, joint::{self, *}, play::pair};
    use sim_core::Random;
    const ROW: usize = 3 * JOINT_WIDTH + 5;
    /// (row, input or None for the bias, weight)
    fn made(set: &[(usize, Option<usize>, f64)]) -> Policy {
        let mut json = serde_json::to_value(joint::founder(Habits { hold: 0.1, space: 1. })).unwrap();
        for &(row, input, v) in set {
            json["weights"][row * ROW + input.map_or(0, |k| k + 1)] = v.into()
        }
        serde_json::from_value(json).unwrap()
    }
    fn random(seed: u32) -> Policy {
        let mut r = Random(seed);
        let mut json = serde_json::to_value(joint::founder(Habits { hold: 1., space: 1. })).unwrap();
        for w in json["weights"].as_array_mut().unwrap() {
            *w = (w.as_f64().unwrap() + (r.draw() - 0.5) * 0.8).into()
        }
        serde_json::from_value(json).unwrap()
    }
    /// Shooting pays near the own speaker, loading always. Passing and awaiting a pass cost something alone.
    /// They pay only as a pair whose places agree.
    fn relay() -> Policy {
        let mut set = vec![(PASS, None, -2.), (MEET, None, -0.2), (PASS, Some(0), -0.1), (MEET, Some(0), -0.1), (SOURCE, None, 0.6), (PICK, None, 1.), (NEAR_, None, 2.),
            (NEAR_, Some(20), -4.), (SOURCE, Some(0), -0.1), (KINDS + PASS, Some(FEEDS), 2.5), (KINDS + MEET, Some(FED), 2.5)];
        for a in [FAR_, AMP_, DEFEND, BLOCK, CLIMB, TRAP, WAIT, PARK] { set.push((a, None, -3.)) }
        made(&set)
    }
    /// Robot 0 is loaded far from home, robot 1 is empty near the wing. No loose notes.
    fn far_load<'a>(c: &'a Control, other: &'a Control, side: usize) -> World<'a> {
        let d = [5, 1, 6, 2, 3, 7].map(|k| &ROSTER[k]);
        let mut w = World::new(d, if side == 0 { [c, other] } else { [other, c] }, 3, false);
        w.set_clock(TELE);
        for n in &mut w.notes { *n = Note::Scored }
        for (i, b) in w.bots.iter_mut().enumerate() {
            b.job = None;
            b.note = None;
            b.b.p = own(1 - side, v(2. + 2. * (i % 3) as f64, 7.))
        }
        let o = side * 3;
        w.bots[o].b.p = own(side, v(9.5, 4.1));
        w.bots[o].note = Some(0);
        w.notes[0] = Note::Held(o);
        w.bots[o + 1].b.p = own(side, v(5.5, 7.3));
        // The third robot is out of action, so the pair is alone.
        w.bots[o + 2].b.p = own(side, v(13., 3.));
        w.bots[o + 2].down = 99.;
        w
    }
    #[test]
    fn founder_has_no_favourite_job() {
        assert_eq!(joint::founder(Habits::default()), Policy::new(ROWS, JOINT_WIDTH));
        let p = joint::founder(Habits { hold: 1., space: 1. });
        let rows: Vec<&[f64]> = p.weights().chunks(ROW).collect();
        for a in (PICK..=PARK).chain([MEET]) {
            assert_eq!(rows[a], rows[START]);
            assert_eq!(rows[KINDS + a], rows[KINDS + START]);
        }
        for a in [BUTTON, HOLD, SPOT] { assert!(rows[a].iter().chain(rows[KINDS + a]).all(|w| *w == 0.)) }
    }
    /// A converted independent coach gives every shared choice the same value, in positions from played matches.
    #[test]
    fn a_converted_coach_keeps_its_values() {
        let (mut r, mut json) = (Random(77), serde_json::to_value(coach_founder()).unwrap());
        for w in json["weights"].as_array_mut().unwrap() {
            *w = (w.as_f64().unwrap() + (r.draw() - 0.5) * 2.).into()
        }
        let old: Policy = serde_json::from_value(json).unwrap();
        let new = joint::from_independent(&old);
        assert!(new.validate(ROWS, JOINT_WIDTH));
        assert!(new.weights()[MEET * ROW..].iter().all(|w| *w == 0.), "MEET and pair rows start at zero");
        let (c, d) = (Control::Coach(old), Control::Joint(new));
        let mut seen = [0; KINDS];
        for (driver, seed) in [(&c, 1), (&d, 2), (&Control::Manual(Style::Cycle), 3)] {
            let mut w = world(driver, seed);
            while w.tick < TICKS {
                for side in (0..2).filter(|_| w.tick % 20 == 0) {
                    for a in w.actors(side) {
                        for k in &a.options {
                            let i = if let Who::Robot(i) = a.who { i } else { side * 3 };
                            let y = d.value(&w, i, k);
                            if k.act == MEET { assert_eq!(y, 0.) } else {
                                let x = c.value(&w, i, k);
                                assert!((x - y).abs() < 1e-9, "{} {x} {y}", NAMES[k.act])
                            }
                            seen[k.act] += 1
                        }
                    }
                }
                w.step()
            }
        }
        // Starting places are values of their own, as the match has begun already.
        for k in PICK..KINDS { assert!(seen[k] > 0, "{} never offered", NAMES[k]) }
        assert_eq!(crate::coach_cli::sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
    /// Moving the crowding cost changes those weights only, and nothing for robots far apart.
    #[test]
    fn the_crowding_cost_moves_to_the_pairs() {
        let (mut r, mut json) = (Random(78), serde_json::to_value(coach_founder()).unwrap());
        for w in json["weights"].as_array_mut().unwrap() {
            *w = (w.as_f64().unwrap() + (r.draw() - 0.5) * 2.).into()
        }
        let old: Policy = serde_json::from_value(json).unwrap();
        let (plain, moved) = (joint::from_independent(&old), joint::from_independent_crowd(&old));
        let mut expect = plain.weights().to_vec();
        for a in START..=PARK {
            let cost = std::mem::take(&mut expect[a * ROW + 1 + CROWDS]);
            expect[(KINDS + a) * ROW + 1 + CLASH] = cost / 2.
        }
        assert_eq!(moved.weights(), expect);
        assert!(moved.weights()[MEET * ROW..KINDS * ROW].iter().all(|w| *w == 0.), "MEET stays at zero");
        // The founders of both kinds agree with the move: the same habit, in its two forms.
        let h = Habits { hold: 1., space: 1. };
        let (a, b) = (joint::from_independent_crowd(&crate::coach::founder(h)), joint::founder(h));
        for (k, (x, y)) in a.weights().iter().zip(b.weights()).enumerate() {
            assert!(x == y || k / ROW % KINDS == MEET, "weight {k}")
        }
    }
    /// The relay start changes three weights only, and a pass gains nothing without its partner.
    #[test]
    fn relay_start_favours_only_the_pair() {
        let h = Habits { hold: 1., space: 1. };
        let plain = joint::founder(h);
        let start = |relay, catch| joint::relay_founder(h, RelayStart { version: RELAY_START, relay, catch });
        assert_eq!(start(0., 0.), plain);
        let p = start(3., 0.5);
        let changed: Vec<(usize, f64)> = p.weights().iter().zip(plain.weights()).enumerate()
            .filter(|(_, (a, b))| a != b).map(|(k, (a, _))| (k, *a)).collect();
        assert_eq!(changed, [(PICK * ROW + 1 + FLYING, 0.5), ((KINDS + PASS) * ROW + 1 + FEEDS, 1.5), ((KINDS + MEET) * ROW + 1 + FED, 1.5)]);
        let zero = zero();
        for side in 0..2 {
            let c = Control::Joint(p.clone());
            let w = far_load(&c, &zero, side);
            let team = w.actors(side);
            for a in &team {
                for k in a.options.iter().filter(|k| matches!(k.act, PASS | MEET)) {
                    let x = joint::single(&w, k);
                    assert_eq!(p.score(k.act, &x), plain.score(k.act, &x))
                }
            }
            let pick = |p: &Policy| {
                let (n, value) = joint::search(&w, side, &team, p, &mut Random(1), LIMIT);
                ((team[0].options[n[0]], team[1].options[n[1]]), value)
            };
            let ((a, b), value) = pick(&p);
            assert_eq!((a.act, b.act, a.target), (PASS, MEET, b.target));
            assert!(value > pick(&plain).1 + 2., "{value}");
        }
        assert!(std::panic::catch_unwind(|| joint::relay_founder(h, RelayStart { version: 2, relay: 1., catch: 0. })).is_err());
    }
    #[test]
    fn a_pair_beats_two_better_single_jobs() {
        let zero = zero();
        for side in 0..2 {
            let o = side * 3;
            for (p, together) in [(relay(), true), (without_pairs(&relay()), false)] {
                let c = Control::Joint(p.clone());
                let w = far_load(&c, &zero, side);
                let team = w.actors(side);
                let n = joint::choose(&w, side, &team, &p, &mut Random(1));
                let (a, b) = (team[0].options[n[0]], team[1].options[n[1]]);
                assert_eq!((a.act, b.act) == (PASS, MEET), together, "{} {}", NAMES[a.act], NAMES[b.act]);
                if together {
                    assert_eq!(a.target, b.target, "the places agree");
                    // Each of them has something better to do alone.
                    let value = |k: &Cand| p.score(k.act, &joint::single(&w, k));
                    let best = |i: usize| team[i].options.iter().map(value).fold(f64::MIN, f64::max);
                    assert!(value(&a) < best(0) && value(&b) < best(1));
                }
                // Listing the team in another order changes nothing.
                let mut back = w.actors(side);
                back.reverse();
                let m = joint::choose(&w, side, &back, &p, &mut Random(9));
                let id = |k: &Cand| (k.act, k.target);
                assert_eq!(id(&back[1].options[m[1]]), id(&a));
                assert_eq!(id(&back[0].options[m[0]]), id(&b));
                assert!(w.bots[o..o + 3].iter().all(|b| b.job.is_none()), "choosing moves nobody");
            }
        }
    }
    /// The whole chain in the real game: thrown by one robot, met by another before it lands, scored by that one.
    #[test]
    fn a_relay_is_played_to_the_end() {
        let zero = zero();
        for side in 0..2 {
            let o = side * 3;
            let c = Control::Joint(relay());
            let mut w = far_load(&c, &zero, side);
            w.step();
            let jobs = [0, 1].map(|k| w.bots[o + k].job.unwrap());
            assert_eq!(jobs.map(|j| j.act), [PASS, MEET]);
            assert_eq!(jobs[0].since, jobs[1].since, "sent out together");
            let (mut ahead, mut by) = (false, None);
            for _ in 0..400 {
                w.step();
                let flying = matches!(w.notes[0], Note::Pass { .. });
                ahead |= flying && w.bots[o + 1].job.is_some_and(|j| j.act == PICK && j.target == 0);
                if let Note::Held(i) = w.notes[0] && i != o { by = by.or(Some(i)) }
                if w.notes[0] == Note::Scored { break }
            }
            assert!(ahead, "went for the note in the air");
            assert_eq!((by, w.stats.relays[side]), (Some(o + 1), 1));
            assert_eq!((w.notes[0], w.stats.points[side][4]), (Note::Scored, 2.));
            // Without pair values the same coach never passes from here.
            let c = Control::Joint(without_pairs(&relay()));
            let mut w = far_load(&c, &zero, side);
            for _ in 0..400 { w.step() }
            assert_eq!((w.stats.relays[side], w.stats.chosen[side][PASS]), (0, 0));
        }
    }
    #[test]
    fn a_flying_note_is_known_by_its_aim_and_to_its_team_only() {
        let c = Control::Joint(relay());
        let mut w = far_load(&c, &c, 0);
        w.bots[0].note = None;
        let aim = own(0, LANDINGS[0]);
        w.passer[0] = Some(0);
        w.notes[0] = Note::Pass { t: w.t() + 1., to: aim + v(0.3, 0.2), aim };
        let see = |w: &World| {
            let team = w.actors(0);
            let x: Vec<_> = team.iter().flat_map(|a| a.options.iter().map(|c| joint::single(w, c).to_vec())).collect();
            (x, joint::search(w, 0, &team, &random(5), &mut Random(1), 6))
        };
        let before = see(&w);
        w.notes[0] = Note::Pass { t: w.t() + 1., to: aim - v(0.4, 0.3), aim };
        assert!(before == see(&w), "the true landing leaks");
        let offered = |w: &World, i: usize, ahead: bool| w.list(i, ahead).iter().any(|k| k.act == PICK && k.target == 0);
        assert!(offered(&w, 1, true) && !offered(&w, 1, false) && !offered(&w, 3, true));
        assert!(w.options(1).iter().all(|k| k.act != MEET), "older coaches keep their choices");
        // The hidden form of the day stays hidden, and so do the opponents' plans.
        for b in &mut w.bots { b.s.speed *= 1.07; b.s.aim *= 0.9; b.s.source *= 0.9 }
        for b in &mut w.bots[3..] {
            b.job = None;
            b.rated = ROSTER[8].clone()
        }
        assert!(before == see(&w), "form or plans leak");
    }
    /// The short search against trying everything, in positions from played matches.
    #[test]
    fn short_search_comes_close_to_the_full_one() {
        let (mut n, mut same, mut lost, mut most) = (0, 0, 0., 0f64);
        for seed in 0..4 {
            let p = random(100 + seed);
            let c = Control::Joint(p.clone());
            let mut w = world(&c, seed);
            while w.tick < TICKS {
                w.step();
                if w.tick % 250 != 0 || w.tick > AUTO && w.tick < AUTO + GAP { continue }
                let team = w.actors(0);
                let (a, x) = joint::search(&w, 0, &team, &p, &mut Random(1), joint::LIMIT);
                let (b, y) = joint::search(&w, 0, &team, &p, &mut Random(1), usize::MAX);
                assert!(x <= y + 1e-9);
                // Listing the actors in another order changes nothing.
                let mut back = team.clone();
                back.reverse();
                let (mut r, z) = joint::search(&w, 0, &back, &p, &mut Random(9), joint::LIMIT);
                r.reverse();
                assert!(r == a && (z - x).abs() < 1e-9);
                n += 1;
                same += (a == b) as u32;
                lost += y - x;
                most = most.max(y - x)
            }
        }
        println!("{n} positions, same choice in {same}, mean loss {:.3}, largest {most:.3}", lost / n as f64);
        assert!(same * 10 >= n * 7, "{same} of {n}");
    }
    #[test]
    fn whole_matches_hold_together() {
        for seed in 0..5 {
            let (c, d) = (Control::Joint(random(seed)), Control::Joint(relay()));
            for (x, y) in [(&c, &d), (&d, &c)] {
                let mut w = World::new(draft(seed).map(|k| &ROSTER[k]), [x, y], seed, false);
                for s in 0..2 {
                    let p = [0, 1, 2].map(|k| w.bots[s * 3 + k].b.p);
                    assert!(p[0] != p[1] && p[1] != p[2] && p[0] != p[2], "one start each")
                }
                while w.tick < TICKS {
                    w.step();
                    assert!(w.stats.longest < 6., "seed {seed}, tick {} stalled for {:.1}s", w.tick, w.stats.longest);
                    assert_eq!(w.count(), 107);
                    assert!(w.bots.iter().all(|b| b.b.p.x.is_finite() && b.b.p != V::ZERO));
                }
            }
            let old = Control::Coach(coach_founder());
            for e in [&d, &old] {
                let m = pair(&c, e, seed);
                assert_eq!(m, pair(&c, e, seed));
                assert_eq!(m, -pair(e, &c, seed));
            }
            assert_eq!(pair(&c, &c, seed), 0.);
        }
    }
    fn coach_founder() -> Policy {
        crate::coach::founder(Habits { hold: 1., space: 1. })
    }
    /// As `nobody_stays_stuck`, each coach against itself. A random coach may park its three robots round an
    /// opponent at the wall for minutes, which no driving can undo, so random ones are left out here.
    #[test]
    fn nobody_waits_for_nothing() {
        for p in [relay(), joint::founder(Habits { hold: 1., space: 1. }), joint::founder(Habits::default())] {
            let c = Control::Joint(p);
            for seed in 0..15 {
                let mut w = world(&c, seed);
                w.play();
                assert!(w.stats.longest < 6., "seed {seed}: {:.1}s", w.stats.longest);
            }
        }
    }
}

/// Defender, traffic and touchable passes (`pressure.rs`). Only `cycle` and single hand-made passes are played here.
mod pressure {
    use super::*;
    use crate::pressure::*;
    use rayon::prelude::*;
    fn pressed<'a>(c: [&'a Control; 2], seed: u32, p: Pressure) -> World<'a> {
        let mut w = World::new(draft(seed).map(|k| &ROSTER[k]), c, seed, false);
        w.pressure = p;
        w
    }
    /// The free drive is the right yardstick: a robot alone on the field loses almost nothing against it.
    #[test]
    fn alone_nothing_is_lost() {
        let c = Control::Manual(Style::Cycle);
        let (mut lost, mut trips) = (0., 0);
        for seed in 620000..620012 {
            let mut w = pressed([&c, &c], seed, Pressure::CENTRE);
            let me = (seed % 6) as usize;
            for i in (0..6).filter(|&i| i != me) {
                w.bots[i].b.p = v(-50., -50. * i as f64);
                w.bots[i].stage = Some((3, 0));
                w.bots[i].down = 1e9
            }
            w.play();
            lost += w.press.tally.delay[me / 3].iter().sum::<f64>();
            trips += w.press.tally.trips[me / 3]
        }
        println!("{:.3} s per trip over {trips} trips", lost / trips as f64);
        assert!(trips > 300 && (lost / trips as f64).abs() < 0.05)
    }
    const ALL: [Pressure; 3] = [Pressure::LOW, Pressure::CENTRE, Pressure::HIGH];
    fn sides() -> (Control, Control) {
        (Control::Manual(Style::Cycle), Control::Manual(Style::Dedicated))
    }
    /// Off: no state is touched, and saved physics look as they always did. Margins against the older program were
    /// compared outside the suite.
    #[test]
    fn off_by_default() {
        assert!(physics().pressure.off() && Physics::NORMAL.pressure == Pressure::OFF);
        assert!(!serde_json::to_string(&Physics::NORMAL).unwrap().contains("pressure"));
        let name = |p| crate::coach_cli::physics_name(&Physics { pressure: p, ..Physics::NORMAL });
        assert!(name(Pressure::OFF) == "normal" && name(Pressure::CENTRE).contains("stay"));
        let c = Control::Manual(Style::Guard);
        let mut w = world(&c, 620001);
        w.play();
        assert_eq!(w.view(4).p, w.bots[4].b.p, "nothing was recorded");
        assert_eq!((w.press.tally.trips, w.press.tally.delay), ([0; 2], [[0.; 4]; 2]));
    }
    #[test]
    fn repeats_exactly() {
        let (a, b) = sides();
        for p in ALL {
            let run = || {
                let mut w = pressed([&a, &b], 620002, p);
                w.play();
                (w.stats.points, w.press.tally.delay, w.bots.iter().map(|b| b.b.p).collect::<Vec<_>>())
            };
            assert!(run() == run())
        }
    }
    /// Both colours play the same game: the defended alliance loses as much on either, within three standard errors.
    #[test]
    fn colours_are_alike() {
        let (a, b) = sides();
        for (x, y) in [(&a, &b), (&a, &a)] {
            let d: Vec<f64> = (620000..620120u32).into_par_iter().map(|seed| {
                // The same robots on both colours. Mirrored play differs only by the draws.
                let d = draft(seed);
                let mut out = [0.; 2];
                for (k, c) in [[x, y], [y, x]].into_iter().enumerate() {
                    let d = if k == 0 { d } else { [d[3], d[4], d[5], d[0], d[1], d[2]] };
                    let mut w = World::new(d.map(|k| &ROSTER[k]), c, seed, false);
                    w.pressure = Pressure::CENTRE;
                    w.play();
                    out[k] = w.score()[k] - w.score()[1 - k]
                }
                out[0] - out[1]
            }).collect();
            let (mean, ci) = crate::play::interval(&d);
            println!("red minus blue {mean:.2} +- {ci:.2}");
            assert!(mean.abs() < 3. * ci / 1.96 && ci < 4.)
        }
    }
    #[test]
    fn nobody_is_frozen() {
        let (a, b) = sides();
        for p in ALL {
            let mut longest = [0f64; 2];
            for seed in 620000..620030 {
                for (k, c) in [[&a, &a], [&a, &b]].into_iter().enumerate() {
                    let mut w = pressed(c, seed, p);
                    w.play();
                    longest[k] = longest[k].max(w.stats.longest)
                }
            }
            println!("longest stop {longest:?}");
            assert!(longest[0] < 6., "traffic alone {longest:?}")
        }
    }
    /// A robot in a corner with the defender on it. A careful defender lets go before five seconds, and
    /// stays off it while it leaves.
    #[test]
    fn pins_are_released() {
        let (a, b) = sides();
        for side in 0..2 {
            let c = if side == 0 { [&b, &a] } else { [&a, &b] };
            let mut w = pressed(c, 620003, Pressure { slip: 0., stay: 99., ..Pressure::CENTRE });
            w.set_clock(TELE);
            let (i, j) = (side * 3, (1 - side) * 3);
            for k in 0..6 {
                w.bots[k].job = None;
                w.bots[k].b.p = v(-50., -50. * k as f64);
                w.bots[k].stage = Some((3, 0));
                w.bots[k].down = 1e9
            }
            for k in [i, j] {
                w.bots[k].stage = None;
                w.bots[k].down = 0.;
                w.bots[k].note = None
            }
            let (mut counted, mut parted) = (0f64, 0f64);
            for _ in 0..160 {
                // The pinned one pushes into the defender and gets nowhere.
                let corner = own(side, v(8., R));
                if !w.released(i, j) { w.bots[j].b.p = corner; w.bots[j].b.vel = v(0., 0.) }
                if w.bots[i].b.p.x < 0. { w.bots[i].b.p = own(side, v(8., R + 0.9)) }
                w.bots[j].job = Some(Job { act: AMP_, target: 0, p: own(1 - side, AMP), aux: v(0., 0.), prob: 1., left: 1., working: false, since: 1. });
                w.bots[i].job = Some(Job { act: DEFEND, target: 0, p: corner, aux: v(0., 0.), prob: 1., left: 0., working: false, since: 1. });
                w.step();
                counted = counted.max(w.pin[i][j].0);
                if w.released(i, j) { parted = parted.max(w.bots[i].b.p.dist(w.bots[j].b.p)) }
            }
            println!("count {counted:.2}, parted {parted:.2} m, {:?}", w.press.tally.releases);
            assert!(w.press.tally.releases[side] >= 1 && counted > 3. && counted < 5. && parted > 1.2);
            assert_eq!(w.stats.fouls[side][4], 0);
        }
    }
    /// One 7 m pass with one opponent at a given place along and beside the lane. Returns whether it was touched and
    /// where the note came down.
    fn one_pass(side: usize, along: f64, beside: f64, tall: bool, block: f64) -> (bool, sim_core::V) {
        let c = Control::Manual(Style::Cycle);
        let mut w = pressed([&c, &c], 620004, Pressure { block, ..Pressure::CENTRE });
        w.set_clock(TELE);
        for k in 0..6 {
            w.bots[k].job = None;
            w.bots[k].b.p = v(-50., -50. * k as f64);
            w.bots[k].stage = Some((3, 0));
            w.bots[k].down = 1e9
        }
        let (i, o) = (side * 3, (1 - side) * 3);
        let (from, to) = (own(side, v(9.5, 1.5)), own(side, v(2.5, 1.5)));
        w.bots[i].b.p = from;
        w.bots[o].b.p = own(side, v(9.5 - along, 1.5 + beside));
        w.bots[o].s.tall = tall;
        let n = w.bots[i].note.take().unwrap();
        let air = 7. / PASS_V + SETTLE;
        w.passer[n] = Some(i);
        w.notes[n] = Note::Pass { t: w.t() + air, to, aim: to };
        w.launched(n, from, to, air);
        for _ in 0..60 { w.step() }
        let Note::Floor(p) = w.notes[n] else { panic!("{:?}", w.notes[n]) };
        assert_eq!(w.press.tally.touched[1 - side], [0; 2]);
        (w.press.tally.touched[side][0] == 1, own(side, p))
    }
    #[test]
    fn passes_can_be_blocked_low_but_not_over_the_top() {
        let air = 7. / PASS_V + SETTLE;
        assert!((height(0., air) - 0.5).abs() < 1e-9 && height(air, air).abs() < 1e-9);
        assert!((1.8..2.2).contains(&(0..100).map(|k| height(k as f64 * air / 100., air)).fold(0., f64::max)));
        for side in 0..2 {
            for (along, beside, tall, hit) in [(1.0, 0., true, true), (3.5, 0., true, false), (6.2, 0., true, true),
                (1.0, 0., false, false), (6.8, 0., false, true), (3.5, 0., false, false), (1.5, 0., false, false), (1.0, 0.9, true, false)] {
                let (touched, p) = one_pass(side, along, beside, tall, 1.);
                assert_eq!(touched, hit, "side {side} along {along} beside {beside} tall {tall}");
                if hit { assert!(p.dist(v(9.5 - along, 1.5)) < 1.9, "dropped at {p:?}") } else { assert!(p.dist(v(2.5, 1.5)) < 1e-9) }
                assert!(!one_pass(side, along, beside, tall, 0.).0);
            }
        }
        // Share of passes that cross a robot standing anywhere in the lane, before the chance `block`.
        for tall in [true, false] {
            let n = 400;
            let hit = (0..n).filter(|k| one_pass(0, 0.9 + 6.1 * (*k as f64 + 0.5) / n as f64, 0.63 * ((k * 7 % 20) as f64 / 10. - 0.95), tall, 1.).0).count();
            println!("tall {tall}: {:.3} of passes are low over a robot in the lane", hit as f64 / n as f64)
        }
    }
    /// A note that comes to rest beside the dedicated defender is taken, and then played like any other.
    #[test]
    fn defender_takes_a_loose_note() {
        let (a, b) = sides();
        for side in 0..2 {
            let c = if side == 0 { [&b, &a] } else { [&a, &b] };
            let mut w = pressed(c, 620005, Pressure::CENTRE);
            w.set_clock(TELE);
            for k in 0..6 {
                w.bots[k].job = None;
                w.bots[k].b.p = v(-50., -50. * k as f64);
                w.bots[k].stage = Some((3, 0));
                w.bots[k].down = 1e9
            }
            // The defender is the alliance's weakest robot. It waits in the lane, with nobody near.
            let i = (side * 3..side * 3 + 3).min_by(|&a, &b| {
                let q = |j: usize| w.bots[j].s.range + w.bots[j].s.speed;
                q(a).total_cmp(&q(b))
            }).unwrap();
            w.bots[i].b.p = own(1 - side, EXIT);
            (w.bots[i].stage, w.bots[i].down, w.bots[i].note) = (None, 0., None);
            w.bots[i].s.floor.1 = 1.;
            let to = own(1 - side, EXIT + v(0., 0.9));
            let n = w.notes.len();
            w.notes.push(Note::Pass { t: w.t() + 0.05, to, aim: to });
            w.passer.push(Some((1 - side) * 3));
            let before = w.stats.theft[side];
            for _ in 0..60 { w.step() }
            assert!(w.stats.theft[side] == before + 1, "side {side}: {:?}", w.notes[n])
        }
    }
    /// Development aid: the longest trips of defended cyclers.
    #[test]
    #[ignore]
    fn look_at_long_trips() {
        let (a, b) = sides();
        for seed in 620500..620530 {
            let mut w = pressed([&a, &b], seed, Pressure::CENTRE);
            let mut shown = 0;
            while w.tick < TICKS {
                w.step();
                for i in 0..3 {
                    if let Some(j) = w.bots[i].job && !j.working && w.t() - j.since > 20. && w.tick % 20 == 0 && shown < 14 && !matches!(j.act, WAIT | CLIMB) {
                        shown += 1;
                        let d = (3..6).find(|&k| w.bots[k].job.is_some_and(|j| j.act == DEFEND)).unwrap_or(3);
                        let (p, q) = (&w.bots[i].b, &w.bots[d].b);
                        println!("{seed} {:.0} r{i} {} {:.0}s at {:.1},{:.1} v {:.1},{:.1} to {:.1},{:.1} | def {d} on {:?} at {:.1},{:.1} v {:.1},{:.1} free {} pin {:.1}", w.t(), NAMES[j.act], w.t() - j.since, p.p.x, p.p.y, p.vel.x, p.vel.y, j.p.x, j.p.y,
                            w.bots[d].job.map(|j| (j.target, j.p.x as f32, j.p.y as f32)), q.p.x, q.p.y, q.vel.x, q.vel.y, w.released(d, i), w.pin[d][i].0)
                    }
                }
            }
        }
    }
}
