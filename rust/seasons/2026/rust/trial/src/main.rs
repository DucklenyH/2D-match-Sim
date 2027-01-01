use rayon::prelude::*;
use serde_json::json;
use sim_core::discovery::{Policy, evolve};
use std::fs;
use trial::decide::{Brain, FEATURES};
use trial::study::*;
use trial::world::*;

fn brain(name: &str) -> Brain {
    // manual | carry | zero | force:N | <file>[@index][:bias][:no=mask]
    match name {
        "manual" => return Brain::Manual { passes: true },
        "carry" => return Brain::Manual { passes: false },
        "zero" => return Brain::Learned(Policy::new(ACTIONS, FEATURES), 0),
        _ => {}
    }
    if let Some(b) = trial::climb::side(name) {
        return b;
    }
    if let Some(b) = trial::coach_cli::side(name) {
        return b;
    }
    if let Some(k) = name.strip_prefix("force:") {
        return Brain::Forced(k.parse().unwrap());
    }
    let mut parts = name.split('+');
    let (file, index) = parts.next().unwrap().split_once('@').expect("file@generation");
    let list: Vec<Policy> = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    let mut p = list[if index == "last" { list.len() - 1 } else { index.parse().unwrap() }].clone();
    assert!(p.validate(ACTIONS, FEATURES));
    if parts.clone().next() == Some("finish") {
        return Brain::Finisher(p);
    }
    let mut off = 0;
    for x in parts {
        if x == "bias" {
            p = p.bias_only()
        } else {
            off = x.strip_prefix("no=").unwrap().split('.').map(|k| 1u16 << k.parse::<u16>().unwrap()).sum()
        }
    }
    Brain::Learned(p, off)
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "coach") {
        return trial::coach_cli::run(&args[1..], brain);
    }
    if args.first().is_some_and(|a| a == "climb") {
        return trial::climb::run(&args[1..], &brain);
    }
    let opt = |k: &str, d: &str| args.iter().position(|a| a == k).map_or(d.to_string(), |i| args[i + 1].clone());
    let num = |k: &str, d: usize| opt(k, &d.to_string()).parse::<usize>().unwrap();
    let real = |k: &str, d: f64| opt(k, &d.to_string()).parse::<f64>().unwrap();
    let d = Physics::from_env();
    let physics = Physics {
        hit_shift: real("--hit", d.hit_shift),
        miss: (d.miss.0, real("--miss", d.miss.1)),
        pass_roll: (d.pass_roll.0, real("--roll", d.pass_roll.1)),
        contact_hit: real("--contact", d.contact_hit),
        intake: real("--intake", d.intake),
        human_hit: real("--human", d.human_hit),
        climb_time: real("--climb", d.climb_time),
        ..d.clone()
    };
    let start = std::time::Instant::now();
    match args[0].as_str() {
        "compare" => {
            let (a, b) = (opt("--a", "manual"), opt("--b", "zero"));
            let mut r = compare(&format!("{a} vs {b}"), &brain(&a), &brain(&b), num("--panel", 1) as u32, num("--pairs", 40), &physics);
            r["physics"] = json!(physics);
            let out = opt("--output", "");
            if !out.is_empty() {
                fs::write(out, serde_json::to_string_pretty(&r).unwrap()).unwrap()
            } else {
                r.as_object_mut().unwrap().remove("pair_margins");
                println!("{}", serde_json::to_string(&r["candidate"]).unwrap());
                println!("{}", serde_json::to_string(&r["opponent"]).unwrap());
            }
        }
        "stalls" => {
            // Longest stand-still per match, worst first.
            let (a, b) = (brain(&opt("--a", "manual")), brain(&opt("--b", "manual")));
            let mut v: Vec<_> = seeds(num("--panel", 9) as u32, num("--pairs", 200)).into_par_iter().map(|s| {
                let w = play(lineup(s), s, [&a, &b], &physics, false);
                (w.stats[0].longest_still.max(w.stats[1].longest_still), s)
            }).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{:?}", &v[..6]);
        }
        "match" => {
            let (a, b) = (brain(&opt("--a", "manual")), brain(&opt("--b", "manual")));
            let seed = num("--seed", 1) as u32;
            let hw = lineup_in(seed, &physics);
            let w = play(hw, seed, [&a, &b], &physics, true);
            println!("{:?} {:?} winner {}", hw.map(|h| h.name), w.score, w.winner);
            println!("{:?}\n{:?}", w.stats[0], w.stats[1]);
            let r = json!({"seed": seed, "robots": hw.map(|h| h.name), "score": w.score, "winner": w.winner, "stats": w.stats, "log": w.log, "frames": w.frames});
            fs::write(opt("--output", "match.json"), serde_json::to_string(&r).unwrap()).unwrap();
        }
        "train" => {
            let seed = num("--seed", 1) as u32;
            let (g, p, n) = (num("--generations", 30), num("--population", 16), num("--pairs", 8));
            let from = opt("--from", "zero");
            let initial = match brain(&from) {
                Brain::Learned(p, _) => p,
                _ => panic!("needs a policy"),
            };
            let list = evolve(initial, seed, g, p, n, |a, b, s| margin(&Brain::Learned(a.clone(), 0), &Brain::Learned(b.clone(), 0), s, &physics));
            let out = opt("--output", "policies.json");
            fs::write(&out, serde_json::to_string(&list).unwrap()).unwrap();
            let kept = list.windows(2).filter(|w| w[0] != w[1]).count();
            println!("{out}: seed {seed}, {g} generations x {p} x {n} pairs, {kept} accepted");
        }
        x => panic!("unknown command {x}"),
    }
    eprintln!("{:.1} s", start.elapsed().as_secs_f64());
}
