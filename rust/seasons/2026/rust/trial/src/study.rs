//! Paired matches between two controllers.
use crate::decide::Brain;
use crate::roster::{Robot, roster, trios};
use crate::world::*;
use rayon::prelude::*;
use serde_json::{Value, json};
use sim_core::Random;
use std::sync::LazyLock;

pub static ROSTER: LazyLock<Vec<Robot>> = LazyLock::new(roster);

pub fn lineup(seed: u32) -> [&'static Robot; 6] {
    trios(seed).map(|k| &ROSTER[k])
}
/// The same robots with the hardware settings of `physics`.
pub fn lineup_in(seed: u32, physics: &Physics) -> [&'static Robot; 6] {
    type Made = Vec<([f64; 4], &'static [Robot])>;
    static MADE: std::sync::Mutex<Made> = std::sync::Mutex::new(vec![]);
    let key = [physics.shoot, physics.hopper, physics.speed, physics.low as u8 as f64];
    if key == [1., 1., 1., 0.] {
        return lineup(seed);
    }
    let mut made = MADE.lock().unwrap();
    let list = made.iter().find(|m| m.0 == key).map(|m| m.1).unwrap_or_else(|| {
        let list = roster().into_iter().map(|r| Robot {
            shoot: r.shoot * key[0],
            hopper: (r.hopper as f64 * key[1]).round().max(1.) as usize,
            speed: r.speed * key[2],
            tall: r.tall && !physics.low,
            ..r
        }).collect::<Vec<_>>().leak() as &'static [Robot];
        made.push((key, list));
        list
    });
    trios(seed).map(|k| &list[k])
}
/// Two matches with the same robots and seed. Each controller plays both colours and both trios.
pub fn pair(a: &Brain, b: &Brain, seed: u32, physics: &Physics) -> [World<'static>; 2] {
    let hw = lineup_in(seed, physics);
    [play(hw, seed, [a, b], physics, false), play(hw, seed, [b, a], physics, false)]
}
pub fn margin(a: &Brain, b: &Brain, seed: u32, physics: &Physics) -> f64 {
    let [x, y] = pair(a, b, seed, physics);
    ((x.score[0] - x.score[1]) as f64 + (y.score[1] - y.score[0]) as f64) / 2.
}
/// Independent match seeds of a named panel.
pub fn seeds(panel: u32, n: usize) -> Vec<u32> {
    let mut r = Random(panel);
    (0..n)
        .map(|_| {
            r.draw();
            r.0 ^ 0x2026_0000
        })
        .collect()
}
pub fn mean_ci(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.)).sqrt();
    (m, 1.96 * sd / n.sqrt())
}
fn round(x: f64) -> f64 {
    (x * 100.).round() / 100.
}
fn totals(list: &[Stats]) -> Value {
    let n = list.len() as f64;
    let f = |g: &dyn Fn(&Stats) -> f64| round(list.iter().map(g).sum::<f64>() / n);
    let by = |g: &dyn Fn(&Stats, usize) -> f64| -> Value {
        (0..ACTIONS).map(|k| (NAMES[k].to_string(), json!(f(&|s| g(s, k))))).collect::<serde_json::Map<_, _>>().into()
    };
    let opening = |k: usize| {
        let v: Vec<f64> = list.iter().filter_map(|s| s.reserve_at_opening.get(k).map(|&x| x as f64)).collect();
        round(v.iter().sum::<f64>() / v.len().max(1) as f64)
    };
    json!({
        "auto_fuel": f(&|s| s.fuel_auto as f64), "auto_tower": f(&|s| s.tower_auto as f64),
        "transition": f(&|s| s.fuel_transition as f64), "shifts": f(&|s| s.fuel_shifts as f64),
        "endgame": f(&|s| s.fuel_endgame as f64), "tower": f(&|s| s.tower as f64),
        "fouls_drawn": f(&|s| s.fouls_drawn as f64), "human_fuel": f(&|s| s.fuel_human as f64),
        "dead_fuel": f(&|s| s.fuel_dead as f64), "shots": f(&|s| s.shots as f64),
        "turret_moving_shots": f(&|s| s.turret_moving_shots as f64),
        "turret_intake_shots": f(&|s| s.turret_intake_shots as f64),
        "turret_collect_shots": f(&|s| s.turret_collect_shots as f64), "hits": f(&|s| s.hits as f64),
        "passes": f(&|s| s.passes as f64), "passes_scored": f(&|s| s.passes_scored as f64),
        "got": {"own": f(&|s| s.got_own as f64), "neutral": f(&|s| s.got_neutral as f64), "opponent": f(&|s| s.got_opponent as f64), "outpost": f(&|s| s.got_outpost as f64)},
        "still_s": f(&|s| s.still), "longest_still_s": f(&|s| s.longest_still),
        "still_in": by(&|s, k| s.still_in[k]),
        "worst_still_s": round(list.iter().map(|s| s.longest_still).fold(0., f64::max)),
        "contact_s": f(&|s| s.contact), "partner_contact_s": f(&|s| s.partner_contact), "pins": f(&|s| s.pins as f64),
        "reserve_at_opening": [opening(0), opening(1)],
        "seconds": by(&|s, k| s.time[k]), "seconds_hub_dark": by(&|s, k| s.time_dead[k]), "picks": by(&|s, k| s.picks[k] as f64),
    })
}
/// What one side did, as sums over the given matches divided by `n`, and rates as total fuel over total time.
fn behaviour(list: &[&(Stats, Deeds)]) -> Value {
    let n = list.len() as f64;
    let sum = |g: &dyn Fn(&(Stats, Deeds)) -> f64| list.iter().map(|x| g(x)).sum::<f64>();
    let f = |g: &dyn Fn(&(Stats, Deeds)) -> f64| round(sum(g) / n);
    let rate = |fuel: f64, time: f64| if time > 0. { json!(round(fuel / time)) } else { Value::Null };
    let passed = sum(&|x| x.0.passes as f64);
    json!({
        "fuel_passed": f(&|x| x.0.passes as f64),
        "passes_by_landing": (0..LANDINGS.len()).map(|k| json!({
            "at": [LANDINGS[k].x, LANDINGS[k].y], "zone": if LANDINGS[k].x < crate::field::LINE { "own" } else { "neutral" },
            "fuel": f(&|x| x.1.passes_to[k] as f64),
        })).collect::<Vec<_>>(),
        "passed_fuel_collected": f(&|x| x.1.pass_collected as f64),
        "passed_fuel_scored": f(&|x| x.0.passes_scored as f64),
        "pass_seconds": f(&|x| x.1.pass_seconds),
        "pass_volley_rate": rate(passed, sum(&|x| x.1.pass_seconds)),
        "pickup_seconds": f(&|x| x.1.pickup_seconds),
        "pickup_rate": rate(sum(&|x| x.1.pickups as f64), sum(&|x| x.1.pickup_seconds)),
        "climb_attempts": ([0, 1, 2].map(|k| f(&|x| x.1.climb_attempts[k] as f64))),
        "climb_successes": ([0, 1, 2].map(|k| f(&|x| x.1.climb_successes[k] as f64))),
        "climb_slips": f(&|x| x.1.climb_slips as f64),
        "final_levels": ([0, 1, 2].map(|k| f(&|x| x.1.final_levels[k] as f64))),
        "zone_seconds": f(&|x| x.1.zone_seconds),
        "defence_seconds": f(&|x| x.0.time[MARK as usize] + x.0.time[BLOCK as usize]),
    })
}
/// Candidate against opponent on a panel, colours swapped.
pub fn compare(name: &str, a: &Brain, b: &Brain, panel: u32, n: usize, physics: &Physics) -> Value {
    let mut r = compare_on(name, a, b, &seeds(panel, n), physics);
    r["panel"] = json!(panel);
    r
}
/// The same on given match seeds.
pub fn compare_on(name: &str, a: &Brain, b: &Brain, list: &[u32], physics: &Physics) -> Value {
    let n = list.len();
    let rows: Vec<_> = list
        .par_iter()
        .map(|&s| {
            let [x, y] = pair(a, b, s, physics);
            let m = [x.score[0] - x.score[1], y.score[1] - y.score[0]];
            (m, [x.score[0], y.score[1]], [x.score[1], y.score[0]], [x.stats[0].clone(), y.stats[1].clone()], [x.stats[1].clone(), y.stats[0].clone()],
                [[0, 1].map(|s| (x.stats[s].clone(), x.deeds[s].clone())), [1, 0].map(|s| (y.stats[s].clone(), y.deeds[s].clone()))])
        })
        .collect();
    let gain: Vec<f64> = rows.iter().map(|r| (r.0[0] + r.0[1]) as f64 / 2.).collect();
    let (m, ci) = mean_ci(&gain);
    let games: Vec<i32> = rows.iter().flat_map(|r| r.0).collect();
    let mine: Vec<f64> = rows.iter().flat_map(|r| r.1).map(f64::from).collect();
    let theirs: Vec<f64> = rows.iter().flat_map(|r| r.2).map(f64::from).collect();
    let red: Vec<f64> = rows.iter().map(|r| (r.0[0] - r.0[1]) as f64 / 2.).collect();
    let red = mean_ci(&red);
    let deeds = |s: usize| behaviour(&rows.iter().flat_map(|r| &r.5).map(|m| &m[s]).collect::<Vec<_>>());
    let each: Vec<Value> = rows.iter().zip(list).flat_map(|(r, seed)| {
        r.5.iter().zip(["red", "blue"]).map(move |(m, colour)| {
            json!({"seed": seed, "candidate_is": colour, "candidate": behaviour(&[&m[0]]), "opponent": behaviour(&[&m[1]])})
        })
    }).collect();
    let out = json!({
        "name": name, "pairs": n, "margin": round(m), "ci95": round(ci),
        "pairs_won": gain.iter().filter(|&&g| g > 0.).count(),
        "matches_won": games.iter().filter(|&&g| g > 0).count(), "matches": games.len(),
        "score": round(mean_ci(&mine).0), "opponent_score": round(mean_ci(&theirs).0),
        "red_advantage": [round(red.0), round(red.1)],
        "candidate": totals(&rows.iter().flat_map(|r| r.3.clone()).collect::<Vec<_>>()),
        "opponent": totals(&rows.iter().flat_map(|r| r.4.clone()).collect::<Vec<_>>()),
        "pair_margins": gain,
        "behaviour": {"candidate": deeds(0), "opponent": deeds(1)},
        "behaviour_by_match": each,
    });
    println!("{name}: margin {:.1} +- {:.1}, {} - {}, won {}/{} matches", m, ci, out["score"], out["opponent_score"], out["matches_won"], out["matches"]);
    out
}
