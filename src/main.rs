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
use karkhana_simulator::{engine::Engine, protocols};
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
    engine: Engine,
    seed: u64,
    paused: bool,
    speed: u64,
    history: VecDeque<Value>,
    latest: Arc<RwLock<Value>>,
    updates: watch::Sender<String>,
}
impl Lab {
    fn new(seed: u64) -> Self {
        let mut lab = Self {
            engine: Engine::new(seed),
            seed,
            paused: false,
            speed: 1,
            history: VecDeque::new(),
            latest: Arc::new(RwLock::new(Value::Null)),
            updates: watch::channel(String::new()).0,
        };
        lab.publish();
        lab
    }
    fn publish(&mut self) -> Value {
        let mut s = self.engine.snapshot();
        s["paused"] = json!(self.paused);
        s["speed"] = json!(self.speed);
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
        if !self.paused {
            for _ in 0..self.speed {
                self.engine.step(1.0);
            }
            self.publish();
        }
    }
    fn apply(&mut self, v: Value) -> Result<Value, String> {
        let fields = v.as_object().ok_or("Expected one JSON command")?;
        match fields.len() {
            1 if v["reset"] == true => {
                self.history.clear();
                self.engine = Engine::new(self.seed);
                self.speed = 1;
                self.paused = false;
            }
            1 if v["paused"].is_boolean() => self.paused = v["paused"] == true,
            1 if matches!(v["speed"].as_u64(), Some(1 | 5 | 20)) => {
                self.speed = v["speed"].as_u64().unwrap()
            }
            1 if v["outage"].is_boolean() => self.engine.control(v)?,
            2 if v["machine"].is_string()
                && (v["running"].is_boolean() || v["fault"].is_boolean()) =>
            {
                self.engine.control(v)?
            }
            _ => return Err("Expected one valid control command".into()),
        }
        Ok(self.publish())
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
        Err(error) => (StatusCode::BAD_REQUEST, Json(json!({"error":error}))).into_response(),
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
#[tokio::main]
async fn main() -> std::io::Result<()> {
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
        .route("/ws", get(stream))
        .fallback(get(asset))
        .layer(DefaultBodyLimit::max(4096))
        .with_state(app);
    println!(
        "Karkhana Simulator | synthetic data only | http://{}",
        server.local_addr()?
    );
    axum::serve(server, routes).await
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
