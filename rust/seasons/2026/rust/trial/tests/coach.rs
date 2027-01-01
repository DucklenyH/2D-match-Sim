//! The coach sees public facts only, treats both colours alike and starts from its editable habits.
use sim_core::{V, discovery::Policy, v};
use trial::coach::{self, Habits, WIDTH, inputs};
use trial::decide::{Brain, candidates, human_candidates};
use trial::field::*;
use trial::study::{lineup, margin};
use trial::world::*;

fn at(t: f64, seed: u32, brain: &Brain) -> World<'static> {
    let mut w = World::new(lineup(seed), seed, Physics::default());
    for k in 0..(t / DT).round() as usize {
        w.step(k, [brain, brain]);
    }
    w
}
fn all(w: &World, side: usize) -> Vec<[f64; WIDTH]> {
    let mut out: Vec<_> = (side * 3..side * 3 + 3).flat_map(|i| inputs(w, i, &candidates(w, i))).collect();
    out.extend(inputs(w, side * 3 + 1, &human_candidates(w, side)));
    out
}
fn neutral() -> Brain {
    Brain::Coach(coach::founder(Habits::default()))
}

#[test]
fn founder_is_neutral_except_for_its_habits() {
    assert_eq!(coach::founder(Habits::default()), Policy::new(ACTIONS, WIDTH));
    let j = serde_json::to_value(coach::founder(Habits { hold: 0.7, space: 0.4 })).unwrap();
    let mut set: Vec<f64> = j["weights"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).filter(|x| *x != 0.).collect();
    set.sort_by(f64::total_cmp);
    assert_eq!(set, [[-0.4; 10], [0.7; 10]].concat());
}

#[test]
fn habits_hold_a_job_and_avoid_a_partner() {
    let mut w = at(40., 3, &neutral());
    // Robot 1 is about to collect the cell that robot 0 is next to as well.
    let options = candidates(&w, 0);
    let c = options.iter().filter(|c| c.action == COLLECT).min_by(|a, b| a.travel.total_cmp(&b.travel)).unwrap();
    let job = Choice { action: COLLECT, target: c.target };
    let n = options.iter().position(|o| (o.action, o.target) == (c.action, c.target)).unwrap();
    w.bots[1].b.p = w.bots[0].b.p;
    w.hw[1] = w.hw[0];
    for (action, done, clash) in [(COLLECT, false, 1.), (COLLECT, true, 0.), (PASS, false, 0.)] {
        w.bots[1].choice = Choice { action, target: if action == PASS { 1 } else { job.target } };
        w.bots[1].done = done;
        w.bots[2].done = true;
        assert_eq!(inputs(&w, 0, &options)[n][37], clash);
    }
    w.bots[1].choice = job;
    w.bots[1].done = false;
    let pick = |w: &World, h: Habits, s: u32| {
        coach::choose(w, 0, &candidates(w, 0), &coach::founder(h), &mut sim_core::Random(s))
    };
    assert!((0..300).all(|s| pick(&w, Habits { hold: 0., space: 1. }, s) != job));
    w.bots[0].choice = job;
    w.bots[0].done = false;
    assert!((0..50).all(|s| pick(&w, Habits { hold: 1., space: 0. }, s) == job));
    // Without habits every kind of job is drawn.
    let kinds: std::collections::BTreeSet<u8> = (0..300).map(|s| pick(&w, Habits::default(), s).action).collect();
    assert!(kinds.len() >= 5, "{kinds:?}");
}

#[test]
fn hidden_facts_do_not_reach_the_coach() {
    for t in [10., 40., 90., 140.] {
        for side in 0..2 {
            let mut w = at(t, 5, &neutral());
            let before = all(&w, side);
            assert!(before.iter().flatten().all(|x| x.is_finite() && x.abs() <= 1.));
            for j in (1 - side) * 3..(1 - side) * 3 + 3 {
                w.bots[j].choice = Choice { action: PASS, target: 3 };
                w.bots[j].b.goal = Some(v(1., 1.));
                w.bots[j].b.want = v(1., 1.);
                w.bots[j].done = !w.bots[j].done;
                w.bots[j].decide = 0.;
            }
            for b in &mut w.bots {
                b.form *= 1.3
            }
            w.human[1 - side] = if w.human[1 - side] == DUMP { KEEP } else { DUMP };
            if t < AUTO_END {
                // The order of the shifts is not settled yet.
                w.winner = 1 - w.winner
            }
            assert!(before == all(&w, side), "{t} {side}");
            // A visible change does arrive.
            w.bots[(1 - side) * 3].b.p = V { x: W / 2., y: H / 2. };
            assert!(before != all(&w, side));
        }
    }
}

#[test]
fn both_colours_see_the_same() {
    let mut w = at(60., 9, &neutral());
    // Blue becomes red turned by half a turn.
    // Staging neither fires nor needs fuel, so both colours stay alike during the step.
    for i in 0..3 {
        w.bots[i].choice = Choice { action: STAGE, target: i as u8 };
        w.hw[i + 3] = w.hw[i];
        let (p, vel) = (w.bots[i].b.p, w.bots[i].b.vel);
        w.bots[i + 3].b.p = rel(1, p);
        w.bots[i + 3].b.vel = rel_dir(1, vel);
        w.bots[i + 3].load = w.bots[i].load.clone();
        w.bots[i + 3].choice = w.bots[i].choice;
        (w.bots[i + 3].tower, w.bots[i + 3].chosen, w.bots[i + 3].done) = (w.bots[i].tower, w.bots[i].chosen, w.bots[i].done);
        w.bots[i + 3].skip = w.bots[i].skip;
    }
    // No fuel near a robot, so that the step below moves none.
    let robots = w.bots.each_ref().map(|b| b.b.p);
    w.balls.retain(|b| b.st == St::Floor && b.p.x < W / 2. - 0.1 && robots.iter().all(|p| p.dist(b.p) > 1.5 && p.dist(rel(1, b.p)) > 1.5));
    w.balls.iter_mut().for_each(|b| (b.vel, b.free) = (V::ZERO, 0.));
    assert!(w.balls.len() > 20);
    let turned: Vec<Ball> = w.balls.iter().map(|b| Ball { p: rel(1, b.p), ..*b }).collect();
    w.balls.extend(turned);
    w.human = [KEEP; 2];
    w.score = [0; 2];
    // A time in AUTO, when both hubs are lit alike, and a step to count the fuel again.
    let idle = Brain::Forced(STAGE);
    for b in &mut w.bots {
        (b.done, b.decide) = (false, 999.)
    }
    w.step(100, [&idle, &idle]);
    for i in 0..3 {
        w.bots[i + 3].b.p = rel(1, w.bots[i].b.p);
        w.bots[i + 3].b.vel = rel_dir(1, w.bots[i].b.vel);
        w.bots[i + 3].tower = w.bots[i].tower;
    }
    w.score = [0; 2];
    let (red, blue): (Vec<_>, Vec<_>) = ((0..3).map(|i| inputs(&w, i, &candidates(&w, i))).collect(), (3..6).map(|i| inputs(&w, i, &candidates(&w, i))).collect());
    for (a, b) in red.iter().flatten().zip(blue.iter().flatten()) {
        for k in 0..WIDTH {
            assert!((a[k] - b[k]).abs() < 0.02, "input {k}: {} and {}", a[k], b[k])
        }
    }
    assert_eq!(red.iter().map(Vec::len).collect::<Vec<_>>(), blue.iter().map(Vec::len).collect::<Vec<_>>());
}

#[test]
fn fixtures_repeat_and_balance_colours() {
    let (a, b) = (neutral(), Brain::Coach(coach::founder(Habits { hold: 1., space: 1. })));
    let p = Physics::default();
    let m = margin(&a, &b, 21, &p);
    assert_eq!(m, margin(&a, &b, 21, &p));
    assert_eq!(m, -margin(&b, &a, 21, &p));
    assert_eq!(margin(&b, &b, 21, &p), 0.);
}
