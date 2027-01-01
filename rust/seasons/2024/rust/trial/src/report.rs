//! What two coaches did in the matches of a panel, for the studies. Everything is read from counters that the world keeps
//! in every match at the moment something happens, so reporting cannot change a match.
use crate::{ROSTER, control::Control, draft, field::*, play::game, world::*};
use rayon::prelude::*;
use serde_json::{Map, Value, json};
use sim_core::V;
use std::collections::BTreeMap;

pub const DEFINITIONS: &str = "All numbers are means per match of one side over both seats, unless a name says otherwise. \
Ordered: a robot was given the job anew (it may be replaced before it is done). Thrown: the note left the robot. \
Completed relay: a passed note picked up by a teammate of the passer, whatever that robot does with it next. \
Recovered: picked up by the passer's side, the passer included. Stolen: picked up by the other side. \
Landing: where thrown notes came to rest, from the announced spot, in metres, pooled over all matches; x points away \
from the own wall and y towards the amp. Climb tried: a robot finished its climbing time. Up at end: on a chain at the \
final buzzer. Slots 1 and 2 are the strong robots, slot 3 the third pick.";

/// One match as the report needs it.
pub struct Played {
    pub score: [f64; 2],
    pub stats: Stats,
    /// Roster place, whether it has an amp mechanism, and whether it hung at the end.
    bots: [(usize, bool, bool); 6],
}
fn played(red: &Control, blue: &Control, seed: u32) -> Played {
    let w = game(red, blue, seed, false);
    let d = draft(seed);
    Played { score: w.score(), bots: std::array::from_fn(|i| (d[i], w.bots[i].s.amp.1 > 0., w.bots[i].stage.is_some())), stats: w.stats }
}
/// Each fixture twice, the first side on red and then on blue.
pub fn play_panel(a: &Control, b: &Control, first: u32, pairs: u32) -> Vec<[Played; 2]> {
    (0..pairs).into_par_iter().map(|k| [played(a, b, first + k), played(b, a, first + k)]).collect()
}
/// The margin of the first side in one fixture, as `coach eval` counts it.
pub fn margin(m: &[Played; 2]) -> f64 {
    let (g, h) = (m[0].score, m[1].score);
    (g[0] - g[1] + h[1] - h[0]) / 2.
}
fn table<T: Into<Value>>(names: &[&str], f: impl Fn(usize) -> T) -> Value {
    names.iter().enumerate().map(|(k, n)| (n.to_string(), f(k).into())).collect::<Map<_, _>>().into()
}
/// One side's measures. `who` is 0 for the first side of the match-up and 1 for the second.
pub fn measures(panel: &[[Played; 2]], who: usize) -> Value {
    // (match, seat of this side)
    let all: Vec<(&Played, usize)> = panel.iter().flat_map(|m| [(&m[0], who), (&m[1], 1 - who)]).collect();
    let n = all.len() as f64;
    let sum = |f: &dyn Fn(&Stats, usize) -> f64| all.iter().map(|(p, s)| f(&p.stats, *s)).sum::<f64>();
    let mean = |f: &dyn Fn(&Stats, usize) -> f64| sum(f) / n;
    // The three robots of this side, over all matches: (match, seat, slot, index)
    let robots: Vec<(&Played, usize, usize)> = all.iter().flat_map(|&(p, s)| (0..3).map(move |k| (p, k, s * 3 + k))).collect();

    // Notes in the amp by slot and robot. A robot that cannot use the amp is listed too, with zeros.
    let mut by: BTreeMap<(usize, usize), [f64; 4]> = BTreeMap::new();
    for &(p, slot, i) in &robots {
        let row = by.entry((slot, p.bots[i].0)).or_default();
        let [tried, scored] = p.stats.amp[i];
        for (x, y) in row.iter_mut().zip([1., p.bots[i].1 as u8 as f64, tried as f64, scored as f64]) { *x += y }
    }
    let amp_rows: Vec<Value> = by.iter().map(|((slot, robot), [matches, capable, tried, scored])| json!({
        "slot": slot + 1, "robot": ROSTER[*robot].name, "capable": *capable > 0., "matches": matches,
        "tried_per_match_played": tried / matches, "scored_per_match_played": scored / matches, "scored_per_match": scored / n})).collect();
    let amp = |f: &dyn Fn(&Played, usize) -> f64| robots.iter().map(|&(p, _, i)| f(p, i)).sum::<f64>();
    let capable = amp(&|p, i| p.bots[i].1 as u8 as f64);
    let scored = amp(&|p, i| p.stats.amp[i][1] as f64);
    let slots = [0, 1, 2].map(|k| robots.iter().filter(|r| r.1 == k).map(|&(p, _, i)| p.stats.amp[i][1] as f64).sum::<f64>() / n);

    let passes = |spot: Option<usize>| -> Vec<(&Pass, usize)> {
        all.iter().flat_map(|(p, s)| p.stats.passes.iter().filter(move |x| x.by / 3 == *s && spot.is_none_or(|k| x.spot == k)).map(move |x| (x, *s))).collect()
    };
    let fate = |list: &[(&Pass, usize)]| {
        let count = |f: &dyn Fn(&Pass) -> bool| list.iter().filter(|(p, _)| f(p)).count() as f64 / n;
        let own_side = |p: &Pass| p.got.is_some_and(|i| i / 3 == p.by / 3);
        json!({"thrown": count(&|_| true), "landed": count(&|p| p.landed.is_some()),
            "completed_relays": count(&|p| own_side(p) && p.got != Some(p.by)), "recovered_by_passer": count(&|p| p.got == Some(p.by)),
            "recovered_by_own_side": count(&own_side), "stolen": count(&|p| p.got.is_some() && !own_side(p)), "never_picked_up": count(&|p| p.got.is_none())})
    };
    let mut spots = Map::new();
    for (k, name) in LANDING_NAMES.iter().enumerate() {
        let list = passes(Some(k));
        let mut row = fate(&list);
        row["ordered"] = mean(&|s, i| s.pass_orders[i][k] as f64).into();
        row["aim"] = json!([LANDINGS[k].x, LANDINGS[k].y]);
        row["landing"] = landing(&list);
        spots.insert(name.to_string(), row);
    }
    let mut pass = fate(&passes(None));
    pass["ordered"] = mean(&|s, i| s.pass_orders[i].iter().sum::<u32>() as f64).into();
    pass["stolen_from_opponent"] = mean(&|s, i| s.theft[i] as f64).into();
    pass["by_spot"] = spots.into();

    let crew = |f: &dyn Fn(&Played, usize) -> f64| amp(f) / n;
    json!({
        "score": mean(&|s, i| s.points[i].iter().sum()),
        "points": table(&CAT, |k| mean(&|s, i| s.points[i][k])),
        "amp": {"tried": crew(&|p, i| p.stats.amp[i][0] as f64), "scored": scored / n, "scored_by_slot": slots,
            "capable_robots": capable / n, "scored_per_capable_robot": if capable > 0. { scored / capable } else { 0. },
            "capable_robots_that_scored": crew(&|p, i| (p.stats.amp[i][1] > 0) as u8 as f64), "by_robot": amp_rows},
        "amp_windows": mean(&|s, i| s.windows[i][0] as f64),
        "amplified_speaker_notes": mean(&|s, i| s.windows[i][1] as f64),
        "passes": pass,
        "job_robot_seconds": table(&[&NAMES[..], &["none"]].concat(), |k| mean(&|s, i| s.ticks[i][k] as f64 * DT)),
        "stage": {"climb_ordered": crew(&|p, i| p.stats.climb[i][0] as f64), "climb_tried": crew(&|p, i| p.stats.climb[i][1] as f64),
            "climb_succeeded": crew(&|p, i| p.stats.climb[i][2] as f64), "up_at_end": crew(&|p, i| p.bots[i].2 as u8 as f64),
            "trap_tried": crew(&|p, i| p.stats.trap[i][0] as f64), "trap_scored": crew(&|p, i| p.stats.trap[i][1] as f64)},
    })
}
/// Where the notes for one spot came to rest, in the thrower's own frame.
fn landing(list: &[(&Pass, usize)]) -> Value {
    let off: Vec<V> = list.iter().filter_map(|(p, s)| p.landed.map(|l| own(*s, l) - own(*s, p.aim))).collect();
    if off.is_empty() { return Value::Null }
    let n = off.len() as f64;
    let mean = off.iter().fold(V::ZERO, |a, b| a + *b) * (1. / n);
    let sd = |f: &dyn Fn(V) -> f64| (off.iter().map(|o| f(*o - mean).powi(2)).sum::<f64>() / n).sqrt();
    let mut miss: Vec<f64> = off.iter().map(|o| o.len()).collect();
    miss.sort_by(f64::total_cmp);
    json!({"notes": off.len(), "mean_offset": [mean.x, mean.y], "sd": [sd(&|o| o.x), sd(&|o| o.y)],
        "mean_distance": miss.iter().sum::<f64>() / n, "median_distance": miss[miss.len() / 2], "p90_distance": miss[((n - 1.) * 0.9).round() as usize],
        "largest_distance": miss[miss.len() - 1], "mean_throw": list.iter().map(|(p, _)| p.from.dist(p.aim)).sum::<f64>() / list.len() as f64})
}
