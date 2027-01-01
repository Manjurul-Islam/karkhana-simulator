//! One simulated timeline: the engine plus clock controls. Shared by the server and the browser demo.
use crate::engine::Engine;
use serde_json::{json, Value};

pub struct Session {
    engine: Engine,
    seed: u64,
    paused: bool,
    speed: u64,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self {
            engine: Engine::new(seed),
            seed,
            paused: false,
            speed: 1,
        }
    }

    pub fn snapshot(&self) -> Value {
        let mut s = self.engine.snapshot();
        s["paused"] = json!(self.paused);
        s["speed"] = json!(self.speed);
        s
    }

    /// Advance by one wall clock second. Returns false while paused.
    pub fn tick(&mut self) -> bool {
        if self.paused {
            return false;
        }
        for _ in 0..self.speed {
            self.engine.step(1.0);
        }
        true
    }

    /// Apply one command. Returns true when it restarted the timeline.
    pub fn apply(&mut self, v: Value) -> Result<bool, String> {
        let fields = v.as_object().ok_or("Expected one JSON command")?;
        match fields.len() {
            1 if v["reset"] == true => {
                *self = Self::new(self.seed);
                return Ok(true);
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
        Ok(false)
    }
}
