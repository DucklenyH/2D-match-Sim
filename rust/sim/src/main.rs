mod server;
use crystal::Crystal as GameImpl;
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sim_core::training::Training;
use sim_core::*;
type Robot = <GameImpl as Game>::Robot;
use std::{array::from_fn, env, fs, time::Instant};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
type Session = Training<GameImpl>;
fn results_dir() -> PathBuf {
    arg("--dir")
        .unwrap_or_else(|| "simulation-results/native".into())
        .into()
}
fn train() -> Result<Value> {
    let dir = results_dir();
    let mut state = match env::args().nth(2).as_deref() {
        Some("start") => {
            if dir.join("checkpoint.json").exists() {
                return Err("Checkpoint exists. Resume it or choose another --dir".into());
            }
            let robots = match arg("--roster") {
                Some(path) => serde_json::from_value(read(&path)?).map_err(|e| e.to_string())?,
                None => GameImpl::presets(),
            };
            let mut run = Session::new::<GameImpl>(robots, !env::args().any(|x| x == "--no-hall"))?;
            run.save(&dir)?;
            run
        }
        Some("resume") => Session::load::<GameImpl>(&dir)?,
        _ => return Err("Use train start or train resume with --until N".into()),
    };
    let until = number("--until", state.generation as usize + 1)?;
    if until <= state.generation as usize || until > u32::MAX as usize {
        return Err("Choose a later generation".into());
    }
    let limit = number("--stages", usize::MAX)?;
    let pause = Arc::new(AtomicBool::new(false));
    let stop = pause.clone();
    ctrlc::set_handler(move || stop.store(true, Ordering::Relaxed)).map_err(|e| e.to_string())?;
    let before = state.total();
    let start = Instant::now();
    for _ in 0..limit {
        if pause.load(Ordering::Relaxed) || state.generation as usize >= until {
            break;
        }
        state.advance::<GameImpl>()?;
        state.save(&dir)?;
    }
    let seconds = start.elapsed().as_secs_f64();
    let n = state.total() - before;
    Ok(
        json!({"id":state.id,"generation":state.generation,"stage":state.stage,"matches":n,"seconds":seconds,"matchesPerSecond":n as f64/seconds,"threads":rayon::current_num_threads()}),
    )
}
type Result<T> = std::result::Result<T, String>;
fn read(path: &str) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
fn arg(key: &str) -> Option<String> {
    env::args().skip_while(|s| s != key).nth(1)
}
fn number(key: &str, default: usize) -> Result<usize> {
    arg(key).map_or(Ok(default), |s| s.parse().map_err(|_| format!("Bad {key}")))
}
#[derive(Deserialize)]
struct Project {
    robots: [Robot; 6],
    seed: u32,
    game: Value,
}
fn project(input: &Value) -> Result<Project> {
    let p: Project = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    let defaults = GameImpl::project();
    if p.seed > i32::MAX as u32
        || ["version", "width", "height", "auto", "teleop", "endgame"]
            .iter()
            .any(|&key| p.game[key].as_f64() != defaults["game"][key].as_f64())
    {
        return Err("Invalid game settings or seed".into());
    }
    for r in &p.robots {
        GameImpl::validate(r)?
    }
    Ok(p)
}
fn run(p: &Project, seed: u32, mode: Mode) -> Outcome {
    play::<GameImpl>(p.robots.each_ref(), seed, mode)
}
fn batch(p: &Project, n: usize, mode: Mode) -> Value {
    let rows:Vec<_>=(0..n).into_par_iter().map(|k|{
 let seed=p.seed.wrapping_add(k as u32)&0x7fffffff;
 let out=run(p,seed,mode);let data=out.data;
 json!({"seed":seed,"score":out.score,"results":data["results"],"bonus":data["bonus"],"stats":data["bots"],"contacts":out.contacts})
 }).collect();
    let mut scores: Vec<f64> = rows
        .iter()
        .map(|r| r["score"][0].as_f64().unwrap())
        .collect();
    scores.sort_by(f64::total_cmp);
    let mean = scores.iter().sum::<f64>() / n as f64;
    let sd =
        (scores.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1).max(1) as f64).sqrt();
    let wins = rows
        .iter()
        .filter(|r| r["score"][0].as_i64() > r["score"][1].as_i64())
        .count();
    let bonus = rows.iter().filter(|r| r["bonus"][0] == true).count();
    json!({"rows":rows,"summary":{"n":n,"mean":mean,"median":(scores[n/2]+scores[(n-1)/2])/2.,"sd":sd,"wins":wins as f64/n as f64,"bonus":bonus as f64/n as f64}})
}
#[derive(Deserialize)]
struct Fixture {
    ids: [usize; 6],
    seed: u32,
}
fn compare(path: &str) -> Result<Value> {
    let fixtures: Vec<Fixture> = serde_json::from_value(read(path)?).map_err(|e| e.to_string())?;
    let pool = GameImpl::presets();
    if fixtures
        .iter()
        .any(|f| f.ids.iter().any(|&i| i >= pool.len()))
    {
        return Err("Unknown robot".into());
    }
    Ok(Value::Array(fixtures.par_iter().map(|f|{
 let m=play::<GameImpl>(f.ids.map(|i|&pool[i]),f.seed,Mode::Contact);
 let fouls=m.data["bots"].as_array().unwrap().iter().map(|b|b["fouls"].as_u64().unwrap()).sum::<u64>();
 json!({"seed":f.seed,"ids":f.ids,"results":m.data["results"],"fouls":fouls,"partner":m.contacts.partner,"idle":m.contacts.idle,"active":m.contacts.active,"inventory":m.data["inventory"]})
 }).collect()))
}
fn execute() -> Result<Value> {
    let threads = number("--threads", 4)?;
    if !(1..=256).contains(&threads) {
        return Err("Invalid thread count".into());
    }
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
        .map_err(|e| e.to_string())?;
    let command = env::args().nth(1).unwrap_or_default();
    if command == "serve" {
        server::serve(results_dir())?;
        return Ok(Value::Null);
    }
    if command == "train" {
        return train();
    }
    let n = number("--count", 40)?;
    if !(1..=100000).contains(&n) {
        return Err("Invalid count".into());
    }
    if command == "fixtures" {
        return compare(&arg("--input").ok_or("Missing --input")?);
    }
    let input = arg("--project").map_or_else(|| Ok(GameImpl::project()), |path| read(&path))?;
    let mut p = project(&input)?;
    if let Some(seed) = arg("--seed") {
        p.seed = seed.parse().map_err(|_| "Invalid seed")?
    }
    match command.as_str(){
 "match"=>Ok(run(&p,p.seed,Mode::Replay).data),
 "batch"=>Ok(batch(&p,n,Mode::Summary)),
 "contact"=>Ok(batch(&p,n,Mode::Contact)),
 "versus"=>{
 for (i,key)in ["--left","--right"].iter().enumerate(){
 let v=read(&arg(key).ok_or("Provide --left and --right JSON files")?)?;
 if let Some(arr)=v.get("robots").unwrap_or(&v).as_array(){
 if arr.len()!=3{return Err("Expected three robots".into())}
 for j in 0..3{let r=serde_json::from_value(arr[j].clone()).map_err(|e|e.to_string())?;GameImpl::validate(&r)?;p.robots[i*3+j]=r}
 }else{let plan=serde_json::from_value(v).map_err(|e|e.to_string())?;if !GameImpl::valid_plan(&plan){return Err("Invalid plan".into())}for j in 0..3{GameImpl::assign(&mut p.robots[i*3+j],&plan)}}
 }
 Ok(batch(&p,n,Mode::Summary))
 }
 "benchmark"=>{
 let pool=GameImpl::presets();
 let play_one=|k:usize|{
 let rs=from_fn(|i|&pool[(i+k)%pool.len()]);play::<GameImpl>(rs,k as u32+42,Mode::Train).score.iter().sum::<i32>()
 };
 let _:i32=(0..threads*2).into_par_iter().map(play_one).sum();
 let start=Instant::now();let points:i32=(0..n).into_par_iter().map(play_one).sum();
 let seconds=start.elapsed().as_secs_f64();
 Ok(json!({"threads":threads,"matches":n,"seconds":seconds,"matchesPerSecond":n as f64/seconds,"points":points}))
 }
 _=>Err("Usage: sim match | batch | versus | contact | fixtures | benchmark [--threads N] [--count N] [--project project.json] [--output result.json]".into())
 }
}
fn main() {
    if let Err(error) = execute().and_then(|v| {
        if let Some(path) = arg("--output") {
            fs::write(path, v.to_string()).map_err(|e| e.to_string())?
        } else {
            println!("{v}")
        }
        Ok(())
    }) {
        eprintln!("{error}");
        std::process::exit(1)
    }
}
