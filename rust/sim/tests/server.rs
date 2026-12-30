//! Starts the real program and talks to it like the page does.
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
struct Sim {
    process: Child,
    port: u16,
    dir: PathBuf,
}
impl Drop for Sim {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
impl Sim {
    fn start(dir: PathBuf) -> Self {
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .unwrap()
            .port();
        let process = Command::new(env!("CARGO_BIN_EXE_sim"))
            .args(["serve", "--threads", "2", "--port", &port.to_string()])
            .arg("--dir")
            .arg(&dir)
            .current_dir(ROOT)
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let sim = Self { process, port, dir };
        let limit = Instant::now() + Duration::from_secs(10);
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(Instant::now() < limit, "the server did not start");
            sleep(Duration::from_millis(20))
        }
        sim
    }
    fn send(&self, head: &str, body: &str) -> (u16, String, Vec<u8>) {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let length = body.len();
        write!(
            stream,
            "{head}\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}"
        )
        .unwrap();
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        let split = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head = String::from_utf8(bytes[..split].to_vec()).unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        let mut body = bytes.split_off(split + 4);
        if head.to_lowercase().contains("transfer-encoding: chunked") {
            body = unchunk(&body)
        }
        (status, head, body)
    }
    fn get(&self, path: &str) -> (u16, String, Vec<u8>) {
        let port = self.port;
        self.send(
            &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}"),
            "",
        )
    }
    fn json(&self, path: &str) -> Value {
        let (status, _, body) = self.get(path);
        assert_eq!(status, 200, "{path}: {}", String::from_utf8_lossy(&body));
        serde_json::from_slice(&body).unwrap()
    }
    fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let port = self.port;
        let (status, _, bytes) = self.send(
            &format!(
                "POST {path} HTTP/1.1\r\nHost: localhost:{port}\r\nContent-Type: application/json"
            ),
            &body.to_string(),
        );
        (status, serde_json::from_slice(&bytes).unwrap())
    }
    fn ok(&self, path: &str, body: Value) -> Value {
        let (status, value) = self.post(path, body);
        assert_eq!(status, 200, "{path}: {value}");
        value
    }
    fn wait(&self, path: &str, done: impl Fn(&Value) -> bool) -> Value {
        let limit = Instant::now() + Duration::from_secs(60);
        loop {
            let value = self.json(path);
            if done(&value) {
                return value;
            }
            assert!(Instant::now() < limit, "{path} never finished: {value}");
            sleep(Duration::from_millis(50))
        }
    }
}
fn unchunk(mut rest: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let end = rest.windows(2).position(|w| w == b"\r\n").unwrap();
        let size = usize::from_str_radix(std::str::from_utf8(&rest[..end]).unwrap(), 16).unwrap();
        if size == 0 {
            return out;
        }
        out.extend(&rest[end + 2..][..size]);
        rest = &rest[end + size + 4..]
    }
}
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn page_matches_and_errors() {
    let sim = Sim::start(folder("matches"));
    // Every file the page loads is served with a type that browsers accept.
    for file in fs::read_dir(Path::new(ROOT).join("web")).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        if !name.ends_with(".LICENSE") {
            let (status, head, body) = sim.get(&format!("/{name}"));
            assert!(status == 200 && !body.is_empty(), "{name}");
            assert!(!name.ends_with(".js") || head.contains("text/javascript"))
        }
    }
    let page = sim.get("/").2;
    assert_eq!(sim.get("/?compare=training&left=1&right=2").2, page);

    let config = sim.json("/config");
    let project = &config["season"];
    let presets = config["presets"].as_array().unwrap();
    assert_eq!(
        presets.len(),
        config["descriptions"].as_array().unwrap().len()
    );
    assert_eq!(config["games"][0]["version"], project["game"]["version"]);
    let ask = json!({"project": project});
    assert_eq!(sim.ok("/validate", ask.clone())["valid"], true);
    let game = sim.ok("/match", ask.clone());
    assert_eq!(game, sim.ok("/match", ask.clone()));
    let frames = game["frames"].as_array().unwrap();
    assert_eq!(frames.last().unwrap()["score"], game["score"]);
    assert_eq!(frames.last().unwrap()["bots"].as_array().unwrap().len(), 6);
    let auto = sim.ok("/auto", ask.clone());
    let auto = auto["frames"].as_array().unwrap();
    assert_eq!(auto[..], frames[..auto.len()]);
    let batch = sim.ok("/batch", json!({"project": project, "count": 6}));
    assert_eq!(batch["summary"]["n"], 6);
    assert_eq!(batch["rows"][0]["score"], game["score"]);

    let mut fast = ask.clone();
    fast["project"]["robots"][0]["speed"] = json!(99);
    let mut other = ask.clone();
    other["project"]["game"]["version"] = json!(-1);
    for (path, body) in [
        ("/match", fast.clone()),
        ("/validate", fast),
        ("/match", other),
        ("/match", json!({})),
        ("/batch", json!({"project": project, "count": 0})),
        ("/nothing", json!({})),
        ("/training", json!({"action": "resume", "id": "1"})),
        (
            "/training",
            json!({"action": "replay", "id": "../x", "generation": 1}),
        ),
        ("/simulation-runs", json!({"entries": []})),
    ] {
        let (status, value) = sim.post(path, body);
        assert_eq!(status, 400, "{path}");
        assert!(value["error"].is_string(), "{path}: {value}")
    }
    for path in [
        "/../Cargo.toml",
        "/..%2fCargo.toml",
        "/none.js",
        "/simulation-runs/..",
        "/training?game=-1",
    ] {
        assert_eq!(sim.get(path).0, 400, "{path}")
    }
    // Other sites cannot reach the server through a name of their own.
    let (status, ..) = sim.send("GET / HTTP/1.1\r\nHost: example.com", "");
    assert_eq!(status, 403);
    let port = sim.port;
    let plain = format!("POST /match HTTP/1.1\r\nHost: localhost:{port}");
    assert_eq!(sim.send(&plain, &ask.to_string()).0, 400)
}

#[test]
fn saved_runs_can_be_reopened_after_a_restart() {
    let dir = folder("runs");
    let sim = Sim::start(dir.clone());
    let mut project = sim.json("/config")["season"].clone();
    project["seed"] = json!(0x7fffffff);
    let entries = json!([
        {"label": "First", "count": 3, "project": project},
        {"label": "Second", "count": 2, "project": project},
    ]);
    let run = sim.ok(
        "/simulation-runs",
        json!({"name": "Test", "entries": entries}),
    );
    let path = format!("/simulation-runs/{}", run["id"].as_str().unwrap());
    let done = sim.wait(&path, |r| r["status"] != "running");
    assert_eq!(
        (&done["status"], &done["completed"]),
        (&json!("completed"), &json!(5))
    );
    drop(sim);

    let sim = Sim::start(dir);
    assert_eq!(sim.json(&path), done);
    assert_eq!(done["entries"][0]["project"], project);
    let list = sim.json("/simulation-runs");
    assert_eq!(list["runs"][0]["name"], "Test");
    let rows: Vec<Value> = String::from_utf8(sim.get(&format!("{path}/results")).2)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0]["seed"], 0x7fffffff);
    assert_eq!(rows[1]["seed"], 0);
    assert_eq!(rows[0]["results"], rows[3]["results"]);
    assert_eq!(rows[4]["label"], "Second");
    let game = sim.ok("/match", json!({"project": project}));
    assert_eq!(game["score"], rows[0]["score"])
}

#[test]
fn training_starts_pauses_resumes_and_replays() {
    let sim = Sim::start(folder("training"));
    assert_eq!(sim.json("/training"), json!({}));
    let config = sim.json("/config");
    let presets = &config["presets"];
    let start = json!({"action": "start", "robots": presets, "hallOfFame": true, "until": 3});
    let run = sim.ok(
        &format!("/training?game={}", config["season"]["game"]["version"]),
        start,
    );
    let id = &run["id"];
    assert_eq!(run["running"], true);
    // A second start would write into the same folder.
    let again = json!({"action": "start", "id": id, "robots": presets});
    assert_eq!(sim.post("/training", again).0, 400);
    sim.wait("/training", |r| r["matches"].as_u64() >= Some(72));
    sim.ok("/training", json!({"action": "pause", "id": id}));
    let paused = sim.wait("/training", |r| r["running"] == false);
    assert!(paused["error"].is_null());
    let matches = paused["matches"].as_u64().unwrap();
    let gen0 = sim.ok("/training", json!({"action": "replay", "id": id, "generation": 0}));
    assert_eq!(gen0["robots"].as_array().unwrap().len(), presets.as_array().unwrap().len());
    // The comparison page asks for six robots as they play together.
    let lineup = json!([0, 1, 2, 3, 4, 5]);
    let shown = sim.ok("/training", json!({"action": "replay", "id": id, "generation": 0, "lineup": lineup}));
    assert_eq!(shown["lineup"].as_array().unwrap().len(), 6);
    let mut project = config["season"].clone();
    project["robots"] = shown["lineup"].clone();
    assert_eq!(sim.ok("/validate", json!({"project": project}))["valid"], true);

    // A restart shows the paused run and can carry on.
    let dir = sim.dir.clone();
    drop(sim);
    let sim = Sim::start(dir);
    assert_eq!(sim.json("/training")["matches"], json!(matches));
    sim.ok(
        "/training",
        json!({"action": "resume", "id": id, "until": 1}),
    );
    sim.wait("/training", |r| r["matches"].as_u64() > Some(matches));
    sim.ok("/training", json!({"action": "pause", "id": id}));
    sim.wait("/training", |r| r["running"] == false);
}
