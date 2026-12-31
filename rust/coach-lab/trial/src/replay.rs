//! One recorded match as JSON for `web/replay.html`. Recording never changes the match.
use crate::{Side, field::*, world::*};
use serde_json::{Value, json};
use sim_core::V;

/// Simulation steps between two frames (0.1 s).
const EVERY: usize = 2;

fn r2(x: f64) -> f64 {
    (x * 100.).round() / 100.
}
fn shape(q: &[V]) -> Value {
    json!(q.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>())
}
fn frame(g: &World) -> Value {
    let bots: Vec<Value> = (0..6)
        .map(|i| {
            let b = &g.bots[i];
            json!([r2(b.b.p.x), r2(b.b.p.y), b.job.act, r2(b.job.p.x), r2(b.job.p.y), b.ball.is_some() as u8, b.elec, g.down(i) as u8])
        })
        .collect();
    let balls: Vec<f64> = g
        .balls
        .iter()
        .filter(|b| matches!(b.at, At::Floor | At::Flight(_)))
        .flat_map(|b| [r2(b.p.x), r2(b.p.y)])
        .collect();
    let cells: Vec<usize> = g.cells.iter().enumerate().filter(|(_, n)| **n > 0).flat_map(|(c, n)| [c, *n as usize]).collect();
    let held = [0, 1].map(|s| g.balls.iter().filter(|b| matches!(b.at, At::Human(o, _, _) if o == s)).count());
    json!([bots, balls, cells, [g.stack(0), g.stack(1)], g.tank, g.score().map(|x| x.round()), held, [g.human[0].elec, g.human[1].elec], g.sink])
}
/// replay A B SEED OUT.json
pub fn run(names: [&str; 2], a: &Side, b: &Side, seed: u32, out: &str) {
    let ids = roster(seed);
    let mut g = World::new(ids, [a.brain(), b.brain()], seed, Rules { record: true, ..Rules::default() });
    let mut frames = vec![];
    while g.tick < STEPS {
        if g.tick % EVERY == 0 {
            frames.push(frame(&g))
        }
        g.step()
    }
    frames.push(frame(&g));
    let events: Vec<&String> = g.log.iter().filter(|l| !l.contains("COACH") && !l.contains(" @ ")).collect();
    let v = json!({
        "sides": names, "seed": seed, "step": EVERY as f64 * DT, "auto": AUTO, "end": END, "last": LAST,
        "robots": ids.map(|i| ROSTER[i].name), "actions": NAMES, "cap": CAP,
        "field": {
            "size": [SIZE.x, SIZE.y], "robot": R, "tank": [TANK.x, TANK.y], "bonus": [BONUS.x, BONUS.y], "tank_r": TANK_R,
            "batter": shape(&BATTER), "divider": shape(&DIVIDER), "dunk_zone": shape(&DUNK_ZONE), "tank_zone": shape(&TANK_ZONE),
            "load_zone": shape(&LOAD_ZONE), "dock": shape(&DOCK), "cells": [NX, NY],
        },
        "score": g.score(), "stats": g.stats, "events": events, "frames": frames,
    });
    std::fs::write(out, v.to_string()).unwrap();
    println!("{out}: {:?}", g.score());
}
