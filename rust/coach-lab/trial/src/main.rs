mod coach;
mod coach_cli;
mod control;
mod field;
mod replay;
#[cfg(test)]
mod tests;
mod world;
use control::Tactic;
use rayon::prelude::*;
use serde_json::json;
use sim_core::discovery::{Policy, evolve};
use world::*;

fn play<'a>(a: Brain<'a>, b: Brain<'a>, seed: u32, rules: Rules) -> World<'a> {
    World::new(roster(seed), [a, b], seed, rules).run()
}
#[derive(Clone)]
enum Side {
    P(Policy),
    T(Tactic),
    /// Coach policy; true for joint choices, false for the independent control.
    Coach(Policy, bool),
    PublicManual,
}
impl Side {
    fn brain(&self) -> Brain<'_> {
        match self {
            Side::P(p) => Brain::Learned(p),
            Side::T(t) => Brain::Tuned(t),
            Side::Coach(p, joint) => Brain::Coach(p, *joint),
            Side::PublicManual => Brain::PublicManual,
        }
    }
}
/// Colour balanced margin of a over b. `off` disables actions for a only.
fn margin(a: &Side, b: &Side, seed: u32, rules: Rules, off: u32) -> (f64, [Stats; 2], [Stats; 2]) {
    let g = play(a.brain(), b.brain(), seed, Rules { off: [off, 0], ..rules });
    let h = play(b.brain(), a.brain(), seed, Rules { off: [0, off], ..rules });
    let (x, y) = (g.score(), h.score());
    let ([a1, b1], [b2, a2]) = (g.stats, h.stats);
    ((x[0] - x[1] + y[1] - y[0]) / 2., [a1, a2], [b1, b2])
}
fn mean_ci(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.)).sqrt();
    (m, 1.96 * sd / n.sqrt())
}
fn average(s: &[Stats]) -> serde_json::Value {
    let mut sum = serde_json::to_value(Stats { start: vec![0.; A], done: vec![0.; A], ..Stats::default() }).unwrap();
    let n = s.len() as f64;
    for k in s {
        for (key, v) in serde_json::to_value(k).unwrap().as_object().unwrap() {
            if let Some(l) = v.as_array() {
                for (i, v) in l.iter().enumerate() {
                    sum[key][i] = json!(sum[key][i].as_f64().unwrap() + v.as_f64().unwrap() / n)
                }
            } else {
                sum[key] = json!(sum[key].as_f64().unwrap() + v.as_f64().unwrap() / n)
            }
        }
    }
    sum
}
fn duel(name: &str, a: &Side, b: &Side, base: u32, count: u32, rules: Rules, off: u32) -> serde_json::Value {
    let rows: Vec<_> = (0..count).into_par_iter().map(|i| margin(a, b, base + i, rules, off)).collect();
    let m: Vec<f64> = rows.iter().map(|r| r.0).collect();
    let (mean, ci) = mean_ci(&m);
    let wins = m.iter().filter(|v| **v > 0.).count();
    let own = average(&rows.iter().flat_map(|r| r.1.clone()).collect::<Vec<_>>());
    let other = average(&rows.iter().flat_map(|r| r.2.clone()).collect::<Vec<_>>());
    let line = |s: &serde_json::Value| {
        let f = |k: &str| s[k].as_f64().unwrap();
        let sum: f64 = ["auto_hoop", "auto_tank", "exit", "hoop", "bonus", "end_tank", "stacks", "foul"].iter().map(|k| f(k)).sum();
        format!(
            "{sum:5.0} | auto {:.0}+{:.0}+{:.0} hoop {:.0} bonus {:.0} end {:.0} stacks {:.0} foulpts {:.0} | clears {:.2} forced {:.2} bon {:.2} stop {:.1} long {:.1} wait {:.0} touch {:.1}/{:.1} res {:.0} hop {:.0} stolen {:.0}",
            f("auto_hoop"), f("auto_tank"), f("exit"), f("hoop"), f("bonus"), f("end_tank"), f("stacks"), f("foul"),
            f("clears"), f("forced_clears"), f("bonuses"), f("stopped"), f("longest_stop"), f("waiting"), f("contact"),
            f("partner"), f("reserve_end"), f("hopper_end"), f("stolen_elec")
        )
    };
    println!("{name}: {mean:+.1} ± {ci:.1}, wins {wins}/{count}\n   A {}\n   B {}", line(&own), line(&other));
    let jobs = |s: &serde_json::Value| (0..A).map(|i| format!("{} {:.1}/{:.1}", NAMES[i], s["done"][i].as_f64().unwrap(), s["start"][i].as_f64().unwrap())).collect::<Vec<_>>().join(", ");
    println!("   jobs A {}", jobs(&own));
    json!({"name": name, "seed": base, "pairs": count, "mean": mean, "ci95": ci, "wins": wins, "a": own, "b": other, "margins": m, "rules": format!("{rules:?}"), "off": off})
}
fn load(path: &str) -> Vec<Policy> {
    let v: Vec<Policy> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert!(v.iter().all(|p| p.validate(A, control::F)));
    v
}
/// policy.json, policy.json:12, policy.json:bias, zero, manual, or manual with changes such as manual,sabotage=95
fn side(s: &str) -> Side {
    if let Some(c) = coach_cli::side(s) {
        return c;
    }
    if s == "zero" {
        return Side::P(Policy::new(A, control::F));
    }
    if let Some(rest) = s.strip_prefix("manual") {
        let mut t = Tactic::default();
        for kv in rest.split(',').filter(|x| !x.is_empty()) {
            let (k, v) = kv.split_once('=').unwrap();
            let f: f64 = v.parse().unwrap();
            match k {
                "elec" => t.elec_starts = f as usize,
                "clear" => t.clear_until = f,
                "stack" => t.clear_stack = f as usize,
                "hoard" => t.hoard = f,
                "hoarders" => t.hoarders = f as usize,
                "sabotage" => t.sabotage = f,
                "bonus" => t.bonus = f,
                "shadow" => t.shadow = f,
                "throw" => t.throw = f > 0.,
                "stage" => t.stage = f,
                _ => panic!("unknown tactic {k}"),
            }
        }
        return Side::T(t);
    }
    let (path, pick) = s.split_once(".json").map(|(a, b)| (format!("{a}.json"), b.trim_start_matches(':'))).unwrap();
    let all = load(&path);
    Side::P(match pick {
        "" => all.last().unwrap().clone(),
        "bias" => all.last().unwrap().bias_only(),
        n => all[n.parse::<usize>().unwrap()].clone(),
    })
}
fn rules(args: &[String]) -> Rules {
    let mut r = Rules::default();
    for a in args {
        let Some((k, v)) = a.split_once('=') else { continue };
        if k.contains(',') || k.starts_with("manual") {
            continue;
        }
        match k {
            "drain" => r.drain = v.parse().unwrap(),
            "feed" => r.feed = v.parse().unwrap(),
            "pour" => r.pour = v.parse().unwrap(),
            "cap" => r.cap = v.parse().unwrap(),
            "dunk" => r.dunk = v.parse().unwrap(),
            "corral_own" => r.corral_own = v == "1",
            "auto_stays" => r.auto_stays = v == "1",
            "sabotage" => r.sabotage = v == "1",
            "throws" => r.throws = v == "1",
            "off" => {}
            _ => panic!("unknown rule {k}"),
        }
    }
    r
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: u32| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match args.first().map(String::as_str) {
        // duel A B seed pairs [out=file] [off=action,action] [rule=value]
        Some("duel") => {
            let off = args.iter().find_map(|a| a.strip_prefix("off=")).map_or(0, |s| {
                s.split(',').fold(0, |m, x| m | 1 << NAMES.iter().position(|n| *n == x).expect("action name"))
            });
            let out = duel(&args[1..].join(" "), &side(&args[1]), &side(&args[2]), n(3, 900000), n(4, 100), rules(&args[5..]), off);
            use std::io::Write;
            std::fs::create_dir_all("results").unwrap();
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open("results/duels.jsonl").unwrap();
            writeln!(f, "{out}").unwrap();
        }
        Some("trace") => {
            let r = Rules { record: true, ..rules(&args[4..]) };
            let (a, b) = (side(&args[1]), side(&args[2]));
            let g = play(a.brain(), b.brain(), n(3, 1), r);
            for l in &g.log {
                println!("{l}")
            }
            println!("roster {:?}", roster(n(3, 1)).map(|i| ROSTER[i].name));
            println!("score {:?}\n{}", g.score(), serde_json::to_string(&g.stats).unwrap());
        }
        // timeline A B seed pairs: share of robot time in each job by 15 s period, for A.
        Some("timeline") => {
            let (a, b) = (side(&args[1]), side(&args[2]));
            let (base, count) = (n(3, 1), n(4, 20));
            let sums: Vec<Vec<f64>> = (0..count)
                .into_par_iter()
                .map(|k| {
                    let mut out = vec![0.; 9 * A];
                    for flip in 0..2 {
                        let brain = if flip == 0 { [a.brain(), b.brain()] } else { [b.brain(), a.brain()] };
                        let mut g = World::new(roster(base + k), brain, base + k, Rules::default());
                        while g.tick < STEPS {
                            let bin = g.tick / 300;
                            g.step();
                            for i in flip * 3..flip * 3 + 3 {
                                out[bin * A + g.bots[i].job.act] += 1. / 1800. / count as f64
                            }
                        }
                    }
                    out
                })
                .collect();
            for bin in 0..9 {
                let mut row: Vec<(f64, usize)> = (0..A).map(|k| (sums.iter().map(|s| s[bin * A + k]).sum(), k)).collect();
                row.sort_by(|a, b| b.0.total_cmp(&a.0));
                let text: Vec<String> = row.iter().filter(|r| r.0 > 0.03).map(|r| format!("{} {:.0}%", NAMES[r.1], r.0 * 100.)).collect();
                println!("{:3}-{:3} s: {}", bin * 15, bin * 15 + 15, text.join(", "))
            }
        }
        Some("speed") => {
            let (a, b) = (side(&args[1]), side(&args[2]));
            let start = std::time::Instant::now();
            for s in 0..20 {
                play(a.brain(), b.brain(), s, Rules::default());
            }
            println!("{:.2} ms per match", start.elapsed().as_secs_f64() * 50.)
        }
        // evolve out seed generations population pairs [start policy]
        Some("evolve") => {
            let r = rules(&args[6..]);
            let first = args.get(6).filter(|s| s.contains(".json")).map_or(Policy::new(A, control::F), |s| match side(s) {
                Side::P(p) => p,
                _ => unreachable!(),
            });
            let start = std::time::Instant::now();
            let all = evolve(first, n(2, 1), n(3, 30) as usize, n(4, 16) as usize, n(5, 8) as usize, |p, q, seed| {
                let g = play(Brain::Learned(p), Brain::Learned(q), seed, r).score();
                let h = play(Brain::Learned(q), Brain::Learned(p), seed, r).score();
                (g[0] - g[1] + h[1] - h[0]) / 2.
            });
            std::fs::create_dir_all("results").unwrap();
            std::fs::write(&args[1], serde_json::to_vec(&all).unwrap()).unwrap();
            let changed = all.windows(2).filter(|w| w[0] != w[1]).count();
            println!("{} generations, {changed} accepted, {:.0} s", all.len() - 1, start.elapsed().as_secs_f64());
        }
        // progress policy.json seed pairs step
        Some("progress") => {
            let all = load(&args[1]);
            let step = n(4, 10) as usize;
            for i in (0..all.len()).step_by(step) {
                let a = Side::P(all[i].clone());
                let f = |b: &Side| {
                    mean_ci(&(0..n(3, 40)).into_par_iter().map(|k| margin(&a, b, n(2, 700000) + k, Rules::default(), 0).0).collect::<Vec<_>>())
                };
                let (z, m) = (f(&side("zero")), f(&side("manual")));
                println!("gen {i}: zero {:+.1} ± {:.1}, manual {:+.1} ± {:.1}", z.0, z.1, m.0, m.1);
            }
        }
        // replay A B seed out.json: a match for web/replay.html.
        Some("replay") => replay::run([&args[1], &args[2]], &side(&args[1]), &side(&args[2]), n(3, 1), &args[4]),
        Some("coach") => coach_cli::run(&args[1..]),
        _ => eprintln!("duel | timeline | trace | speed | evolve | progress | coach"),
    }
}
