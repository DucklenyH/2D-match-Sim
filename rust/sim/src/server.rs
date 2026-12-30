//! Loopback-only viewer. Keep the request dispatcher short while workers run a stage.
use super::*;
use sim_core::training::{Team, now};
use std::{
    io::{Read, Write},
    path::Path,
    sync::Mutex,
    thread,
    time::Duration,
};
use tiny_http::{Header, Method, Request, Response, Server};
type Shared = Arc<Mutex<Value>>;
struct App {
    dir: PathBuf,
    status: Shared,
    pause: Arc<AtomicBool>,
    busy: Arc<AtomicBool>,
}
fn error(e: impl ToString) -> String {
    e.to_string()
}
fn load(path: &Path) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).map_err(error)?).map_err(error)
}
fn persist(dir: &Path, run: &Value) -> Result<()> {
    let tmp = dir.join("info.tmp");
    fs::write(&tmp, run.to_string())
        .and_then(|_| fs::rename(tmp, dir.join("info.json")))
        .map_err(error)
}
fn saved(dir: &Path, run: &mut Value) -> Result<()> {
    let mut file = fs::File::create(dir.join("results.ndjson")).map_err(error)?;
    let mut done = 0;
    for i in 0..run["entries"].as_array().unwrap().len() {
        let mut p = project(&run["entries"][i]["project"])?;
        let count = run["entries"][i]["count"].as_u64().unwrap() as usize;
        let mut n = 0;
        while n < count {
            let size = (count - n).min(128);
            let mut result = batch(&p, size, Mode::Summary);
            let mut buffer = Vec::new();
            for row in result["rows"].as_array_mut().unwrap() {
                row["entryIndex"] = json!(i);
                row["label"] = run["entries"][i]["label"].clone();
                row["matchIndex"] = json!(n);
                writeln!(buffer, "{row}").map_err(error)?;
                n += 1;
            }
            file.write_all(&buffer).map_err(error)?;
            done += size;
            p.seed = p.seed.wrapping_add(size as u32) & 0x7fffffff;
            run["entries"][i]["completed"] = json!(n);
            run["completed"] = json!(done);
            run["updatedAt"] = json!(now());
            persist(dir, run)?;
        }
    }
    Ok(())
}
impl App {
    fn launch(&self, body: &Value) -> Result<Value> {
        if self.busy.load(Ordering::Acquire) {
            return Err("A saved run is already running".into());
        }
        let mut entries = body["entries"]
            .as_array()
            .filter(|a| (1..=64).contains(&a.len()))
            .ok_or("Choose 1–64 entries")?
            .clone();
        let mut total = 0;
        for (i, e) in entries.iter_mut().enumerate() {
            project(&e["project"])?;
            total += e["count"]
                .as_u64()
                .filter(|n| (1..=100000).contains(n))
                .ok_or("Invalid count")?;
            e["entryIndex"] = json!(i);
            e["completed"] = json!(0);
        }
        let id = now().to_string();
        let dir = self.dir.join("runs").join(&id);
        fs::create_dir(&dir).map_err(error)?;
        let mut run = json!({"id":id,"name":body["name"].as_str().unwrap_or("Simulation"),"createdAt":now(),"updatedAt":now(),"status":"running","entries":entries,"total":total,"completed":0});
        persist(&dir, &run)?;
        let initial = run.clone();
        let busy = self.busy.clone();
        busy.store(true, Ordering::Release);
        thread::spawn(move || {
            match saved(&dir, &mut run) {
                Ok(()) => run["status"] = json!("completed"),
                Err(e) => {
                    run["status"] = json!("failed");
                    run["error"] = json!(e)
                }
            }
            if let Err(e) = persist(&dir, &run) {
                eprintln!("{e}")
            }
            busy.store(false, Ordering::Release);
        });
        Ok(initial)
    }
    fn training(&self, body: &Value) -> Result<Value> {
        let mut view = self.status.lock().unwrap();
        if body.is_null() {
            return Ok(view.clone());
        }
        let action = body["action"].as_str().ok_or("Specify an action")?;
        if action == "replay" {
            let id = body["id"]
                .as_str()
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
                .ok_or("Invalid run ID")?;
            let generation = body["generation"].as_u64().ok_or("Missing generation")?;
            let mut file = load(&self.dir.join(id).join(format!("{generation}.json")))?;
            // With six robot numbers, also those robots as they play together: each side with the plan of that trio.
            if !body["lineup"].is_null() {
                let ids: [usize; 6] = serde_json::from_value(body["lineup"].clone()).map_err(error)?;
                let team: Team<Robot, <GameImpl as Game>::Plan> =
                    serde_json::from_value(file.clone()).map_err(error)?;
                if ids.iter().any(|&i| i >= team.robots.len()) {
                    return Err("Unknown robot in the lineup".into());
                }
                let sides = [[ids[0], ids[1], ids[2]], [ids[3], ids[4], ids[5]]];
                file["lineup"] = json!(sides.map(|s| team.alliance::<GameImpl>(s)).concat());
                file["lineupPlans"] = json!(sides.map(|s| team.plan(s).map(GameImpl::describe_plan)))
            }
            return Ok(file);
        }
        if body["id"] != view["id"] {
            return Err("Training run changed. Refresh the page.".into());
        }
        if action == "pause" {
            self.pause.store(true, Ordering::Release);
            return Ok(view.clone());
        }
        if view["running"] == true {
            return Err("Training is running".into());
        }
        let mut state = match action {
            "start" => Session::new::<GameImpl>(
                serde_json::from_value(body["robots"].clone()).map_err(error)?,
                body["hallOfFame"] != false,
            )?,
            "resume" => Session::load::<GameImpl>(&self.dir)?,
            _ => return Err("Unknown training action".into()),
        };
        let until = body["until"].as_u64().unwrap_or(u32::MAX as u64);
        if until <= state.generation as u64 || until > u32::MAX as u64 {
            return Err("Invalid target generation".into());
        }
        if action == "start" {
            state.save(&self.dir)?
        }
        *view = state.status::<GameImpl>(true);
        let (pause, status, dir) = (self.pause.clone(), self.status.clone(), self.dir.clone());
        pause.store(false, Ordering::Release);
        thread::spawn(move || {
            while !pause.load(Ordering::Acquire) && (state.generation as u64) < until {
                if let Err(e) = state.advance::<GameImpl>().and_then(|_| state.save(&dir)) {
                    let mut current = status.lock().unwrap();
                    current["error"] = json!(e);
                    current["running"] = json!(false);
                    return;
                }
                *status.lock().unwrap() = state.status::<GameImpl>(true);
            }
            status.lock().unwrap()["running"] = json!(false);
        });
        Ok(view.clone())
    }
    fn api(&self, path: &str, body: Value) -> Result<Value> {
        match path {
            "config" => {
                let season = GameImpl::project();
                let presets = GameImpl::presets();
                let descriptions: Vec<_> = presets.iter().map(GameImpl::describe).collect();
                Ok(
                    json!({"season":season,"local":true,"games":[{"version":GameImpl::VERSION,"year":GameImpl::VERSION,"name":season["game"]["name"],"project":season}],"presets":presets,"descriptions":descriptions}),
                )
            }
            "training" => self.training(&body),
            "simulation-runs" if !body.is_null() => self.launch(&body),
            "simulation-runs" => {
                let mut runs = vec![];
                for dir in fs::read_dir(self.dir.join("runs"))
                    .map_err(error)?
                    .flatten()
                {
                    if let Ok(mut info) = load(&dir.path().join("info.json")) {
                        if let Some(entries) = info["entries"].as_array_mut() {
                            for e in entries {
                                e.as_object_mut().unwrap().remove("project");
                            }
                        }
                        runs.push(info);
                    }
                }
                runs.sort_by_key(|v| std::cmp::Reverse(v["createdAt"].as_u64()));
                Ok(json!({"runs":runs}))
            }
            "match" | "auto" | "batch" | "validate" => {
                let p = project(&body["project"])?;
                match path {
                    "validate" => Ok(
                        json!({"valid":true,"descriptions":p.robots.each_ref().map(GameImpl::describe)}),
                    ),
                    "batch" => Ok(batch(
                        &p,
                        body["count"]
                            .as_u64()
                            .filter(|n| (1..=1000).contains(n))
                            .ok_or("Use saved runs for more than 1,000 matches")?
                            as usize,
                        Mode::Summary,
                    )),
                    _ => Ok(run(
                        &p,
                        p.seed,
                        if path == "auto" {
                            Mode::Auto
                        } else {
                            Mode::Replay
                        },
                    )
                    .data),
                }
            }
            _ => Err("Unknown endpoint".into()),
        }
    }
    fn dispatch(&self, req: &mut Request) -> Result<Response<std::io::Cursor<Vec<u8>>>> {
        let url = req.url().to_owned();
        let (path, query) = url
            .trim_start_matches('/')
            .split_once('?')
            .unwrap_or((url.trim_start_matches('/'), ""));
        let get = *req.method() == Method::Get;
        if !get && *req.method() != Method::Post {
            return Err("Unsupported method".into());
        }
        if path == "training"
            && query
                .split('&')
                .filter_map(|s| s.strip_prefix("game="))
                .any(|s| s != GameImpl::VERSION.to_string())
        {
            return Err("Unknown game".into());
        }
        if get {
            let path = if path.is_empty() { "index.html" } else { path };
            if path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
            {
                let kind = match path.rsplit_once('.').map(|(_, s)| s) {
                    Some("html") => "text/html; charset=utf-8",
                    Some("css") => "text/css",
                    Some("js") => "text/javascript; charset=utf-8",
                    Some("png") => "image/png",
                    _ => "",
                };
                if !kind.is_empty() {
                    return Ok(response(
                        fs::read(Path::new("web").join(path)).map_err(error)?,
                        kind,
                    ));
                }
            }
            if let Some(id) = path.strip_prefix("simulation-runs/") {
                let id = run_id(id)?;
                return Ok(response(
                    fs::read(self.dir.join("runs").join(id).join("info.json")).map_err(error)?,
                    "application/json",
                ));
            }
        }
        let body = if get {
            Value::Null
        } else {
            if !req.headers().iter().any(|h| {
                h.field.equiv("Content-Type")
                    && h.value.as_str().split(';').next() == Some("application/json")
            }) {
                return Err("Expected JSON".into());
            }
            let mut bytes = Vec::new();
            req.as_reader()
                .take(8_388_609)
                .read_to_end(&mut bytes)
                .map_err(error)?;
            if bytes.len() > 8_388_608 {
                return Err("Request too large".into());
            }
            serde_json::from_slice(&bytes).map_err(error)?
        };
        Ok(response(
            self.api(path, body)?.to_string().into_bytes(),
            "application/json",
        ))
    }
}
fn run_id(s: &str) -> Result<&str> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
        Ok(s)
    } else {
        Err("Invalid run".into())
    }
}
fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k, v).unwrap()
}
fn response(data: Vec<u8>, kind: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_data(data)
        .with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "no-store"))
}
pub fn serve(dir: PathBuf) -> Result<()> {
    let port = number("--port", 4520)?;
    if port == 0 || port > 65535 {
        return Err("Invalid port".into());
    }
    let server = Server::http(format!("127.0.0.1:{port}")).map_err(error)?;
    let runs = dir.join("runs");
    fs::create_dir_all(&runs).map_err(error)?;
    for d in fs::read_dir(&runs).map_err(error)?.flatten() {
        if let Ok(mut info) = load(&d.path().join("info.json"))
            && info["status"] == "running"
        {
            info["status"] = json!("interrupted");
            persist(&d.path(), &info)?
        }
    }
    let initial = if dir.join("checkpoint.json").exists() {
        Session::load::<GameImpl>(&dir)?.status::<GameImpl>(false)
    } else {
        json!({})
    };
    let app = App {
        dir,
        status: Arc::new(Mutex::new(initial)),
        pause: Arc::default(),
        busy: Arc::default(),
    };
    eprintln!("Listening on http://127.0.0.1:{port}");
    let stopping = Arc::new(AtomicBool::new(false));
    let stop = stopping.clone();
    ctrlc::set_handler(move || stop.store(true, Ordering::Release)).map_err(error)?;
    while !stopping.load(Ordering::Acquire) {
        let Some(mut req) = server
            .recv_timeout(Duration::from_millis(200))
            .map_err(error)?
        else {
            continue;
        };
        if !req.headers().iter().any(|h| {
            h.field.equiv("Host")
                && [format!("127.0.0.1:{port}"), format!("localhost:{port}")]
                    .contains(&h.value.to_string())
        }) {
            let _ = req.respond(Response::empty(403));
            continue;
        }
        if req.method() == &Method::Get
            && let Some(id) = req
                .url()
                .strip_prefix("/simulation-runs/")
                .and_then(|s| s.strip_suffix("/results"))
                .and_then(|s| run_id(s).ok())
            && let Ok(file) = fs::File::open(app.dir.join("runs").join(id).join("results.ndjson"))
        {
            let _ = req.respond(
                Response::from_file(file)
                    .with_header(header("Content-Type", "application/x-ndjson"))
                    .with_header(header(
                        "Content-Disposition",
                        "attachment; filename=results.ndjson",
                    )),
            );
            continue;
        }
        let response = app.dispatch(&mut req).unwrap_or_else(|e| {
            response(
                json!({"error":e}).to_string().into_bytes(),
                "application/json",
            )
            .with_status_code(400)
        });
        let _ = req.respond(response);
    }
    app.pause.store(true, Ordering::Release);
    while app.status.lock().unwrap()["running"] == true {
        thread::sleep(Duration::from_millis(50))
    }
    Ok(())
}
