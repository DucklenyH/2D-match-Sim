use rayon::prelude::*;
use serde_json::{Value, json};
use sim_core::discovery::{Policy, evolve};
use std::{fs, time::Instant};
use trial::{ROSTER, control::*, draft, joint, play::*, pressure, search, tools, world::*};

fn versus(a: &Control, b: &Control, seed: u32, n: u32) -> Value {
    let m: Vec<f64> = (0..n).into_par_iter().map(|k| pair(a, b, seed + k)).collect();
    let (mean, ci) = interval(&m);
    json!({"pairs": n, "first_seed": seed, "mean": mean, "ci95": ci,
        "won": m.iter().filter(|x| **x > 0.).count(), "margins": m})
}
/// What side A did against B, averaged over both seats.
fn profile(a: &Control, b: &Control, seed: u32, n: u32) -> Value {
    let all: Vec<(Stats, usize)> = (0..n * 2).into_par_iter().map(|k| {
        let s = seed + k / 2;
        if k % 2 == 0 { (game(a, b, s, false).stats, 0) } else { (game(b, a, s, false).stats, 1) }
    }).collect();
    let g = all.len() as f64;
    let sum = |f: &dyn Fn(&Stats, usize) -> f64| (all.iter().map(|(s, i)| f(s, *i)).sum::<f64>() / g * 100.).round() / 100.;
    let mut totals: Vec<f64> = all.iter().map(|(s, i)| s.points[*i].iter().sum()).collect();
    totals.sort_by(f64::total_cmp);
    let q = |p: f64| totals[(p * (g - 1.)) as usize];
    let points: Value = CAT.iter().enumerate().map(|(k, n)| (n.to_string(), json!(sum(&|s, i| s.points[i][k])))).collect::<serde_json::Map<_, _>>().into();
    let act: Value = NAMES.iter().enumerate().map(|(k, n)| (n.to_string(), json!({
        "chosen": sum(&|s, i| s.chosen[i][k] as f64), "done": sum(&|s, i| s.done[i][k] as f64),
        "ok": sum(&|s, i| s.hit[i][k] as f64), "interrupted": sum(&|s, i| s.cut[i][k] as f64), "robot_seconds": sum(&|s, i| s.ticks[i][k] as f64 * DT)}))).collect::<serde_json::Map<_, _>>().into();
    json!({"score": {"mean": sum(&|s, i| s.points[i].iter().sum()), "p10": q(0.1), "median": q(0.5), "p90": q(0.9)},
        "points": points, "actions": act, "idle_robot_seconds": sum(&|s, i| s.idle[i]),
        "longest_stop": all.iter().map(|x| x.0.longest).fold(0., f64::max),
        "partner_contact_s": sum(&|s, i| s.partner[i] as f64 * DT), "opponent_contact_s": sum(&|s, i| s.opponent[i] as f64 * DT),
        "fouls_committed": FOUL.iter().enumerate().map(|(k, n)| (n.to_string(), json!(sum(&|s, i| s.fouls[i][k] as f64)))).collect::<serde_json::Map<_, _>>(),
        "amp_windows": sum(&|s, i| s.windows[i][0] as f64), "amplified_notes": sum(&|s, i| s.windows[i][1] as f64),
        "relays_completed": sum(&|s, i| s.relays[i] as f64), "passes_recovered": sum(&|s, i| s.passes_got[i] as f64), "passes_stolen": sum(&|s, i| s.theft[i] as f64)})
}
/// zero | cycle | guard | dedicated | joint side[!nopairs][!nopass][!list=N] | file.json[@generation][!bias][!act:amp,pass][!in:9,10]
fn load(name: &str) -> Control {
    if let Some(c) = tools::load(name) { return c }
    let mut parts = name.split('!');
    let mut c = base(parts.next().unwrap());
    for p in parts {
        if let (Control::Joint(policy), Some(n)) = (&c, p.strip_prefix("list=")) {
            c = Control::Listed(policy.clone(), n.parse().expect("options per robot"));
            continue;
        }
        if let Control::Joint(policy) = &mut c {
            *policy = match p {
                "nopairs" => joint::without_pairs(policy),
                "nopass" => joint::without_passes(policy),
                _ => panic!("a joint coach takes !nopairs, !nopass, then !list=N"),
            };
            continue;
        }
        if let Control::Manual(s) = c { c = Control::Cut(s, 0) }
        if let Control::Cut(_, mask) = &mut c {
            for a in p.strip_prefix("act:").expect("act: only").split(',') {
                *mask |= 1 << NAMES.iter().position(|n| *n == a).expect("action")
            }
            continue;
        }
        let Control::Learned { policy, no_action, no_input } = &mut c else { panic!("only learned policies can be cut") };
        match p.split_once(':') {
            None if p == "bias" => *policy = policy.bias_only(),
            Some(("act", l)) => for a in l.split(',') {
                *no_action |= 1 << NAMES.iter().position(|n| *n == a).expect("action")
            },
            Some(("in", l)) => for k in l.split(',') { *no_input |= 1 << k.parse::<u32>().unwrap() },
            _ => panic!("unknown cut {p}"),
        }
    }
    c
}
fn base(name: &str) -> Control {
    match name {
        "zero" => Control::learned(&Policy::new(ACTIONS, FEATURES)),
        "cycle" => Control::Manual(Style::Cycle),
        "guard" => Control::Manual(Style::Guard),
        "dedicated" => Control::Manual(Style::Dedicated),
        f => {
            // file.json, or file.json@generation
            let (f, g) = f.split_once('@').map_or((f, None), |(a, b)| (a, Some(b.parse::<usize>().unwrap())));
            let all: Vec<Policy> = serde_json::from_str(&fs::read_to_string(f).unwrap()).unwrap();
            let p = &all[g.unwrap_or(all.len() - 1)];
            assert!(p.validate(ACTIONS, FEATURES), "policy does not fit this game");
            Control::learned(p)
        }
    }
}
/// `from=prog:A@0,prog:B@1` and `rivals=...` of a refit.
fn plans(a: &[String], key: &str) -> Vec<program::Alliance> {
    a.iter().filter_map(|x| x.strip_prefix(key)).flat_map(|x| x.split(',')).map(|n| match load(n) { Control::Program(a) => *a, _ => panic!("{n} is not a program") }).collect()
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |k: usize, d: u32| a.get(k).map_or(d, |x| x.parse().expect("number"));
    let clock = Instant::now();
    match a.first().map(String::as_str) {
        Some("trace") => {
            let (x, y) = (load(&a[1]), load(&a[2]));
            let w = game(&x, &y, num(3, 1), true);
            println!("{:?}", draft(num(3, 1)).map(|k| ROSTER[k].name));
            for (t, i, s) in w.trace.as_ref().unwrap() {
                println!("{t:6.2} {} {s}", ["R0", "R1", "R2", "B0", "B1", "B2"][*i])
            }
            println!("{:?} {:?}", w.score(), w.stats.points)
        }
        Some("versus") => {
            let mut v = versus(&load(&a[1]), &load(&a[2]), num(3, 1), num(4, 60));
            v.as_object_mut().unwrap().remove("margins");
            println!("{} v {}: {v}", a[1], a[2]);
        }
        // Lines "name A B seed pairs" from a file, one table row each.
        Some("table") => {
            let rows: Vec<Value> = fs::read_to_string(&a[1]).unwrap().lines().filter(|l| !l.trim().is_empty()).map(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                let mut v = versus(&load(f[1]), &load(f[2]), f[3].parse().unwrap(), f[4].parse().unwrap());
                v["name"] = f[0].into();
                v["a"] = f[1].into();
                v["b"] = f[2].into();
                println!("{:<26} {:8.1} +- {:<5.1} won {}/{}", f[0], v["mean"].as_f64().unwrap(), v["ci95"].as_f64().unwrap(), v["won"], v["pairs"]);
                v
            }).collect();
            fs::write(&a[2], serde_json::to_string(&rows).unwrap()).unwrap();
        }
        // league A-list B-list seed pairs out: every line "name side" of one list against every line of the other, same fixtures.
        Some("league") => {
            let list = |f: &str| -> Vec<(String, Control)> { fs::read_to_string(f).unwrap().lines().filter_map(|l| l.split_once(' ')).map(|(n, c)| (n.into(), load(c.trim()))).collect() };
            let (x, y) = (list(&a[1]), list(&a[2]));
            let (seed, n) = (num(3, 1), num(4, 60));
            let games: Vec<f64> = (0..x.len() * y.len() * n as usize).into_par_iter().map(|g| {
                let (ij, k) = (g / n as usize, g as u32 % n);
                pair(&x[ij / y.len()].1, &y[ij % y.len()].1, seed + k)
            }).collect();
            let rows: Vec<Value> = games.chunks(n as usize).enumerate().map(|(ij, m)| {
                let (mean, ci) = interval(m);
                let (p, q) = (&x[ij / y.len()].0, &y[ij % y.len()].0);
                println!("{p:<14} {q:<14} {mean:8.2} +- {ci:.2}");
                json!({"a": p, "b": q, "mean": mean, "ci95": ci, "margins": m})
            }).collect();
            fs::write(&a[5], serde_json::to_string(&json!({"first_seed": seed, "pairs": n, "physics": physics(), "rows": rows})).unwrap()).unwrap();
        }
        Some("profile") => println!("{:#}", profile(&load(&a[1]), &load(&a[2]), num(3, 1), num(4, 60))),
        Some("pressure") => println!("{:#}", pressure::calibrate(num(1, 620000), num(2, 60))),
        Some("train") => {
            let (out, seed, gens, pop, pairs) = (&a[1], num(2, 2024), num(3, 30) as usize, num(4, 16) as usize, num(5, 8) as usize);
            assert!(!fs::exists(out).unwrap(), "refusing to overwrite {out}");
            let start = match a.get(6) { Some(f) => match load(f) { Control::Learned { policy, .. } => policy, _ => panic!() }, None => Policy::new(ACTIONS, FEATURES) };
            let h = evolve(start, seed, gens, pop, pairs, |p, q, s| pair(&Control::learned(p), &Control::learned(q), s));
            fs::write(out, serde_json::to_string(&h).unwrap()).unwrap();
            let changes = h.windows(2).filter(|w| w[0] != w[1]).count();
            println!("{out}: seed {seed}, {gens} generations, population {pop}, {pairs} pairs, {changes} accepted");
        }
        // search H|F seed first-fixture games epochs cells start dir [meet] [single]
        Some("search") => {
            let has = |x: &str| a[9..].iter().any(|y| y == x);
            search::search(&a[8], search::Settings { arm: search::Arm::read(&a[1]), seed: num(2, 1), first_fixture: num(3, 0), goal: if has("meet") { search::Goal::planted(num(2, 1)) } else { search::Goal::Match },
                games: num(4, 0) as u64, epochs: num(5, 20) as usize, cells: num(6, 200) as usize, start: num(7, 2000) as usize, single: has("single"), physics: *physics(),
                from: plans(&a[9..], "from="), rivals: plans(&a[9..], "rivals=") })
        }
        Some("behave") => println!("{:#}", tools::behaviour(&load(&a[1]), &load(&a[2]), num(3, 1), num(4, 60))),
        Some("spread") => println!("{:#}", search::spread(&a[1])),
        Some("numbers") => println!("{:#}", tools::numbers()),
        _ => println!("search H|F seed first-fixture games epochs cells start dir [meet] [single] | behave A B seed pairs | numbers | league A-list B-list seed pairs out | trace A B seed | versus A B seed pairs | profile A B seed pairs | train out seed generations population pairs [start] | pressure seed pairs"),
    }
    eprintln!("{:.1}s", clock.elapsed().as_secs_f64());
}
