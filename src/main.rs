use axum::{
    extract::{
        ws::{Message, WebSocketUpgrade},
        DefaultBodyLimit, State,
    },
    http::{HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use karkhana_simulator::{protocols, scenario::Scenario, session::Session};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, RwLock},
    time::Duration,
};
use tokio::sync::watch;

#[derive(rust_embed::RustEmbed)]
#[folder = "ui/dist/"]
struct Dashboard;

async fn asset(uri: Uri) -> Response {
    let file = match uri.path() {
        "/" => "index.html",
        p => p.trim_start_matches('/'),
    };
    match Dashboard::get(file) {
        Some(data) => (
            [
                (
                    "content-type",
                    mime_guess::from_path(file)
                        .first_or_octet_stream()
                        .to_string(),
                ),
                ("x-content-type-options", "nosniff".into()),
            ],
            data.data.into_owned(),
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

struct Lab {
    session: Session,
    history: VecDeque<Value>,
    latest: Arc<RwLock<Value>>,
    updates: watch::Sender<String>,
}
impl Lab {
    fn new(seed: u64) -> Self {
        let mut lab = Self {
            session: Session::new(seed),
            history: VecDeque::new(),
            latest: Arc::new(RwLock::new(Value::Null)),
            updates: watch::channel(String::new()).0,
        };
        lab.publish();
        lab
    }
    fn publish(&mut self) -> Value {
        let s = self.session.snapshot();
        if self
            .history
            .back()
            .is_some_and(|p| p["time_s"] == s["time_s"])
        {
            self.history.pop_back();
        }
        if self.history.len() >= 300 {
            self.history.pop_front();
        }
        self.history.push_back(s.clone());
        *self.latest.write().unwrap() = s.clone();
        self.updates.send_replace(s.to_string());
        s
    }
    fn tick(&mut self) {
        if self.session.tick() {
            self.publish();
        }
    }
    fn apply(&mut self, v: Value) -> Result<Value, String> {
        if self.session.apply(v)? {
            self.history.clear();
        }
        Ok(self.publish())
    }
    fn open(&mut self, scenario: Scenario) -> Value {
        self.session.open(scenario);
        self.history.clear();
        self.publish()
    }
}

type Shared = Arc<Mutex<Lab>>;
async fn state(State(app): State<Shared>) -> Json<Value> {
    Json(app.lock().unwrap().history.back().unwrap().clone())
}
async fn history(State(app): State<Shared>) -> Json<VecDeque<Value>> {
    Json(app.lock().unwrap().history.clone())
}
fn permitted(headers: &HeaderMap) -> bool {
    let Some(host) = headers.get("host").and_then(|h| h.to_str().ok()) else {
        return false;
    };
    if !matches!(host.split(':').next(), Some("localhost" | "127.0.0.1")) {
        return false;
    }
    headers
        .get("origin")
        .is_none_or(|o| o.to_str().ok() == Some(format!("http://{host}").as_str()))
}
async fn control(State(app): State<Shared>, headers: HeaderMap, Json(v): Json<Value>) -> Response {
    if !permitted(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match app.lock().unwrap().apply(v) {
        Ok(s) => Json(s).into_response(),
        Err(error) => rejected(error),
    }
}
fn rejected(error: String) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": error }))).into_response()
}
async fn save_scenario(State(app): State<Shared>) -> Response {
    match app.lock().unwrap().session.recording() {
        Ok(file) => ([("content-type", "application/json")], file).into_response(),
        Err(error) => rejected(error),
    }
}
async fn open_scenario(State(app): State<Shared>, headers: HeaderMap, file: String) -> Response {
    if !permitted(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match Scenario::parse(&file) {
        Ok(scenario) => Json(app.lock().unwrap().open(scenario)).into_response(),
        Err(error) => rejected(error),
    }
}
async fn stream(State(app): State<Shared>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    if !permitted(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut rx = app.lock().unwrap().updates.subscribe();
    ws.max_message_size(4096).on_upgrade(move |mut socket|async move{
        loop{
            let text=rx.borrow_and_update().clone();
            if socket.send(Message::Text(text.into())).await.is_err(){break;}
            loop {
                tokio::select!{
                    changed=rx.changed()=>if changed.is_err(){return}else{break},
                    incoming=socket.recv()=>match incoming {
                        None | Some(Err(_)) => return,
                        Some(Ok(Message::Close(_))) => {
                            // Poll once more to flush the automatic WebSocket close reply.
                            let _ = tokio::time::timeout(Duration::from_secs(1), socket.recv()).await;
                            return;
                        }
                        _ => {}
                    }
                }
            }
        }
    })
}
fn option<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name)
        .map(|v| v.parse().unwrap_or_else(|_| panic!("Invalid {name}")))
        .unwrap_or(default)
}
const USAGE: &str = "Usage:
  karkhana-simulator                 start the dashboard, API and virtual PLCs
  karkhana-simulator run FILE...     play scenario files and check the results

`run` exits with 0 if every check passed, 1 if a check failed and 2 if a file is not valid.
Settings (PORT, PLC_BASE, SEED, BIND) are environment variables. See README.md.";

/// Play scenarios as fast as possible without opening any port. Returns the exit code.
fn run(files: &[String]) -> i32 {
    let mut code = 0;
    for file in files {
        let parsed = std::fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|text| Scenario::parse(&text));
        let scenario = match parsed {
            Ok(scenario) => scenario,
            Err(error) => {
                eprintln!("ERROR {file}: {error}");
                code = 2;
                continue;
            }
        };
        let (name, checks) = (scenario.name.clone(), scenario.checks());
        let mut session = Session::new(scenario.seed);
        session.open(scenario);
        while !session.finished() {
            session.tick();
        }
        let failures = session.failures();
        let passed = checks - failures.len();
        let verdict = if failures.is_empty() { "PASS" } else { "FAIL" };
        println!("{verdict}  {file}: {name} ({passed} of {checks} checks passed)");
        for failure in failures {
            println!("      {failure}");
            code = code.max(1);
        }
    }
    code
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => serve().await,
        ["run", _, ..] => std::process::exit(run(&args[1..])),
        ["--version" | "-V"] => {
            println!("karkhana-simulator {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["--help" | "-h" | "help"] => {
            println!("{USAGE}");
            Ok(())
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2)
        }
    }
}

/// Ctrl+C or `docker stop`. In a container this is process 1, which ignores both unless it asks for them.
async fn stop_requested() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = terminate.recv() => return,
                result = tokio::signal::ctrl_c() => if result.is_ok() { return },
            }
        }
    }
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}

async fn serve() -> std::io::Result<()> {
    let port = option("PORT", 8986u16);
    let base = option("PLC_BASE", 15020u16);
    let bind = option("BIND", std::net::Ipv4Addr::LOCALHOST);
    let server = tokio::net::TcpListener::bind((bind, port)).await?;
    let lab = Lab::new(option("SEED", 42));
    if base != 0 {
        assert!((1024..=65532).contains(&base), "Invalid PLC_BASE");
        protocols::start(lab.latest.clone(), base).await?;
    }
    let app = Arc::new(Mutex::new(lab));
    let clock = app.clone();
    tokio::spawn(async move {
        let mut every = tokio::time::interval(Duration::from_secs(1));
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        every.tick().await;
        loop {
            every.tick().await;
            clock.lock().unwrap().tick();
        }
    });
    let routes = Router::new()
        .route("/api/state", get(state))
        .route("/api/history", get(history))
        .route("/api/control", post(control))
        .route(
            "/api/scenario",
            get(save_scenario)
                .post(open_scenario)
                .layer(DefaultBodyLimit::max(1024 * 1024)),
        )
        .route("/ws", get(stream))
        .fallback(get(asset))
        .layer(DefaultBodyLimit::max(4096))
        .with_state(app);
    println!(
        "Karkhana Simulator | synthetic data only | http://{}",
        server.local_addr()?
    );
    // Do not wait for open WebSockets: they stay connected for as long as a dashboard is open.
    tokio::select! {
        result = axum::serve(server, routes) => result,
        () = stop_requested() => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_history_and_replay() {
        let mut lab = Lab::new(13);
        let first = lab.history[0].clone();
        for _ in 0..310 {
            lab.tick()
        }
        assert_eq!(lab.history.len(), 300);
        assert_eq!(lab.apply(json!({"reset":true})).unwrap(), first);
        assert_eq!(lab.history.len(), 1);
    }
}
