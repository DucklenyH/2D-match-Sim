use super::*;
use rayon::prelude::*;
use sim_core::training::Training;

/// Preset numbers of one legal lineup per case, red first.
const LINEUPS: [[usize; 6]; 4] = [
    [0, 1, 2, 3, 4, 5],
    [0, 4, 8, 1, 6, 5],
    [6, 7, 9, 3, 1, 8],
    [3, 6, 2, 7, 0, 9],
];
fn lineup(pool: &[Robot], ids: [usize; 6]) -> [&Robot; 6] {
    ids.map(|i| &pool[i])
}
fn varied() -> Vec<Robot> {
    let mut pool = Crystal::presets();
    let mut rng = Random(5);
    let plans = Crystal::plans();
    for (i, r) in pool.iter_mut().enumerate() {
        for generation in 0..i as u32 {
            let donor = r.clone();
            Crystal::mutate(r, &donor, generation, &mut rng)
        }
        r.alliance_plan = Some(plans[4]);
    }
    pool
}

#[test]
fn presets_and_plans_are_valid_and_the_first_six_form_two_alliances() {
    let pool = Crystal::presets();
    for r in &pool {
        Crystal::validate(r).unwrap()
    }
    for s in 0..2 {
        assert!(Crystal::legal(from_fn(|k| &pool[3 * s + k])))
    }
    assert!(!Crystal::legal([&pool[0], &pool[1], &pool[3]]));
    assert!(Crystal::plans().iter().all(Crystal::valid_plan))
}

#[test]
fn the_same_seed_gives_the_same_match_recorded_or_not() {
    for pool in [Crystal::presets(), varied()] {
        for (seed, ids) in LINEUPS.into_iter().enumerate() {
            let game = |mode| play::<Crystal>(lineup(&pool, ids), seed as u32, mode);
            let [a, b, c] = [Mode::Summary, Mode::Replay, Mode::Replay].map(game);
            assert_eq!(a.data["results"], b.data["results"]);
            assert_eq!(a.data["inventory"], b.data["inventory"]);
            assert_eq!(b.data, c.data);
            assert_eq!(game(Mode::Train).score, a.score);
            assert_eq!(game(Mode::Contact).score, a.score);
            // AUTO alone is the start of the full match.
            let auto = game(Mode::Auto).data["frames"].take();
            let auto = auto.as_array().unwrap();
            assert_eq!(auto[..], b.data["frames"].as_array().unwrap()[..auto.len()])
        }
    }
    let pool = Crystal::presets();
    let score = |seed| play::<Crystal>(lineup(&pool, LINEUPS[0]), seed, Mode::Train).score;
    assert_ne!([score(1), score(2)], [score(3), score(4)])
}

#[test]
fn swapping_the_colours_favours_nobody() {
    let pool = Crystal::presets();
    // Red minus blue in points and foul credit, averaged over both ways round.
    let rows: Vec<[f64; 2]> = (0..240u32)
        .into_par_iter()
        .map(|seed| {
            let [a, b, c, x, y, z] = lineup(&pool, LINEUPS[seed as usize % 4]);
            let games = [[a, b, c, x, y, z], [x, y, z, a, b, c]]
                .map(|r| play::<Crystal>(r, seed, Mode::Summary).data["results"].take());
            ["total", "credit"].map(|key| {
                let gap = |r: &Value| r[0][key].as_f64().unwrap() - r[1][key].as_f64().unwrap();
                (gap(&games[0]) + gap(&games[1])) / 2.
            })
        })
        .collect();
    let n = rows.len() as f64;
    // Blue's poles are rotated and not mirrored. That alone is worth about one point.
    for (k, allowed) in [(0, 1.5), (1, 0.)] {
        let mean = rows.iter().map(|r| r[k]).sum::<f64>() / n;
        let square = rows.iter().map(|r| (r[k] - mean).powi(2)).sum::<f64>();
        let se = (square / n / (n - 1.)).sqrt();
        assert!(se < 1.5, "too noisy to notice anything: {se}");
        assert!(mean.abs() < allowed + 2. * se, "red gains {mean} ± {se}")
    }
}

#[test]
fn robots_keep_moving_stay_outside_solids_and_lose_no_piece() {
    let pool = Crystal::presets();
    let total: Vec<Contacts> = (0..12u32)
        .into_par_iter()
        .map(|seed| {
            // Leave out the defender, who can hold a robot up for long.
            let robots = lineup(&pool, LINEUPS[seed as usize % 2]);
            let mut state = Crystal::start(robots, seed, false);
            for tick in 0..Crystal::STEPS {
                state.step(tick);
                for b in &state.bots {
                    assert!(
                        b.body.docked || field().clear(b.p(), b.body.r - 0.03),
                        "seed {seed}, tick {tick}: in a solid at {:?}",
                        b.p()
                    )
                }
                if tick % 50 == 0 {
                    assert_eq!(state.finish()["inventory"]["total"], 112)
                }
            }
            play::<Crystal>(robots, seed, Mode::Contact).contacts
        })
        .collect();
    let share = |part: fn(&Contacts) -> u32, of: fn(&Contacts) -> u32| {
        total.iter().map(part).sum::<u32>() as f64 / total.iter().map(of).sum::<u32>() as f64
    };
    let partner = share(|c| c.partner, |c| c.ticks);
    let idle = share(|c| c.idle, |c| c.active);
    let longest = total.iter().map(|c| c.longest).max().unwrap() as f64 / 10.;
    assert!(partner < 0.01, "partners touch {partner}");
    assert!(idle < 0.05, "idle {idle}");
    assert!(longest < 30., "{longest} s without progress")
}

#[test]
fn contact_fouls_need_their_trigger_and_work_for_both_colours() {
    let pool = Crystal::presets();
    for i in [0, 3] {
        let j = (i + 3) % 6;
        let start = |t: f64, victim: V| {
            let mut state = Crystal::start(lineup(&pool, LINEUPS[0]), 1, false);
            state.t = t;
            state.bots[j].body.p = world(victim, i / 3);
            state.bots[i].body.p = world(victim - v(0.8, 0.), i / 3);
            state
        };
        let normal = world(v(1., 0.), 0) * if i == 0 { 1. } else { -1. };
        // A pin counts after three seconds and not before.
        let mut state = start(60., v(8., 2.5));
        state.bots[i].mark = Some(j);
        let mut link = Link {
            called: -99.,
            ..Default::default()
        };
        let mut ticks = 0;
        while state.score() == [0, 0] {
            state.contact(i, j, normal, 0, &mut link);
            state.t += DT;
            ticks += 1;
            assert!(ticks < 100)
        }
        assert!((60..=62).contains(&ticks), "{ticks}");
        let mut expected = [0, 0];
        expected[1 - i / 3] = 5;
        assert_eq!(state.score(), expected);
        // Touching a robot that hangs costs 15, once.
        for (docked, points) in [(false, 0), (true, 15)] {
            let mut state = start(150., v(8., 2.5));
            state.bots[j].body.docked = docked;
            let mut link = Link {
                called: -99.,
                ..Default::default()
            };
            for _ in 0..10 {
                state.contact(i, j, normal, 0, &mut link)
            }
            expected[1 - i / 3] = points;
            assert_eq!(state.score(), expected)
        }
    }
}

#[test]
fn robot_mutations_stay_legal_and_survive_saving() {
    let mut pool = Crystal::presets();
    let start: Vec<Value> = pool
        .iter()
        .cloned()
        .map(|mut r| {
            Crystal::baseline(&mut r);
            json!(r)
        })
        .collect();
    let mut rng = Random(9);
    let (mut learned, mut tuned) = (0, 0);
    for generation in 0..600 {
        let k = rng.index(pool.len());
        let donor = pool[rng.index(pool.len())].clone();
        Crystal::mutate(&mut pool[k], &donor, generation, &mut rng);
        let r = &pool[k];
        Crystal::validate(r).unwrap();
        learned += u32::from(r.learned_crystal_policy.is_some());
        tuned += u32::from(r.crystal_tuning.is_some());
        let text = serde_json::to_string(r).unwrap();
        let copy: Robot = serde_json::from_str(&text).unwrap();
        assert_eq!(serde_json::to_string(&copy).unwrap(), text);
        // Training never changes hardware.
        let mut plain = r.clone();
        Crystal::baseline(&mut plain);
        assert_eq!(json!(plain), start[k])
    }
    assert!(learned > 50 && tuned > 50)
}

#[test]
fn plan_mutations_stay_legal_and_reach_every_choice() {
    let plans = Crystal::plans();
    let mut rng = Random(1);
    let mut seen = std::collections::HashSet::new();
    for start in &plans {
        let mut p = *start;
        for _ in 0..1500 {
            p = Crystal::mutate_plan(&p, &plans[rng.index(plans.len())], &mut rng);
            assert!(Crystal::valid_plan(&p), "{p:?}");
            let p = json!(p);
            for k in 0..3 {
                seen.insert(format!("job {k} {}", p["jobs"][k]));
            }
            for key in ["after", "lost"] {
                seen.insert(format!("{key} {}", p[key]));
            }
            for key in ["helpers", "lead", "giveUp"] {
                seen.insert(format!("{key} {}", p["race"][key]));
            }
        }
    }
    assert_eq!(seen.len(), 15 + 4 + 3 + 3 + 12 + 19, "{seen:?}")
}

#[test]
fn training_resumes_to_the_same_checkpoint() {
    let dir = std::env::temp_dir().join(format!("crystal-test-{}", std::process::id()));
    let new = || {
        let robots = Crystal::presets()[..6].to_vec();
        let mut run = Training::<Crystal>::new::<Crystal>(robots, true).unwrap();
        run.stage = 5; // The last robot, then the first plan test.
        run
    };
    let state = |run: &Training<Crystal>| {
        let mut value = json!(run);
        value["id"] = Value::Null;
        value["saved"] = Value::Null;
        value
    };
    let (mut whole, mut broken) = (new(), new());
    for _ in 0..2 {
        whole.advance::<Crystal>().unwrap();
        broken.advance::<Crystal>().unwrap();
        broken.save(&dir).unwrap();
        broken = Training::<Crystal>::load::<Crystal>(&dir).unwrap();
        assert_eq!(state(&whole), state(&broken))
    }
    std::fs::remove_dir_all(dir).unwrap()
}
