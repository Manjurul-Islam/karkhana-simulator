//! One simulated timeline: the engine plus clock controls, recording and scenario playback.
//! Shared by the server, the `run` command and the browser demo.
use crate::engine::Engine;
use crate::scenario::{self, Action, Scenario, MAX_STEPS};
use serde_json::{json, Value};

/// Room left in a recording for the closing checks.
const MAX_COMMANDS: usize = MAX_STEPS - 10;
/// Mismatches listed in each snapshot. `failed` always has the full count.
const LISTED: usize = 5;

struct Playback {
    scenario: Scenario,
    next: usize,
    passed: usize,
    failures: Vec<String>,
}

pub struct Session {
    engine: Engine,
    /// Used after a reset. A scenario can bring its own.
    default_seed: u64,
    seed: u64,
    paused: bool,
    speed: u64,
    commands: Vec<Value>,
    playback: Option<Playback>,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self {
            engine: Engine::new(seed),
            default_seed: seed,
            seed,
            paused: false,
            speed: 1,
            commands: Vec::new(),
            playback: None,
        }
    }

    pub fn snapshot(&self) -> Value {
        let mut s = self.engine.snapshot();
        s["paused"] = json!(self.paused);
        s["speed"] = json!(self.speed);
        if let Some(p) = &self.playback {
            s["scenario"] = json!({
                "name": p.scenario.name,
                "checks": p.scenario.checks(),
                "passed": p.passed,
                "failed": p.failures.len(),
                "failures": p.failures.iter().take(LISTED).collect::<Vec<_>>(),
                "finished": self.finished(),
            });
        }
        s
    }

    /// Advance by one wall clock second. Returns false while paused.
    pub fn tick(&mut self) -> bool {
        if self.paused {
            return false;
        }
        for _ in 0..self.speed {
            self.engine.step(1.0);
            self.play_due_steps();
        }
        true
    }

    /// Apply one command. Returns true when it restarted the timeline.
    pub fn apply(&mut self, v: Value) -> Result<bool, String> {
        let fields = v.as_object().ok_or("Expected one JSON command")?;
        match fields.len() {
            1 if v["reset"] == true => {
                *self = Self::new(self.default_seed);
                return Ok(true);
            }
            1 if v["paused"].is_boolean() => self.paused = v["paused"] == true,
            1 if matches!(v["speed"].as_u64(), Some(1 | 5 | 20)) => {
                self.speed = v["speed"].as_u64().unwrap()
            }
            1 if v["outage"].is_boolean() => self.control(v)?,
            2 if v["machine"].is_string()
                && (v["running"].is_boolean() || v["fault"].is_boolean()) =>
            {
                self.control(v)?
            }
            _ => return Err("Expected one valid control command".into()),
        }
        Ok(false)
    }

    /// Restart the timeline with the scenario's seed and play its steps as the clock reaches them.
    pub fn open(&mut self, scenario: Scenario) {
        *self = Self {
            default_seed: self.default_seed,
            playback: Some(Playback {
                next: 0,
                passed: 0,
                failures: Vec::new(),
                scenario,
            }),
            ..Self::new(0)
        };
        self.seed = self.playback.as_ref().unwrap().scenario.seed;
        self.engine = Engine::new(self.seed);
        self.play_due_steps();
    }

    /// True once every step of the open scenario has been played.
    pub fn finished(&self) -> bool {
        self.playback
            .as_ref()
            .is_none_or(|p| p.next == p.scenario.steps.len())
    }

    /// Every failed check so far.
    pub fn failures(&self) -> &[String] {
        self.playback.as_ref().map_or(&[], |p| &p.failures)
    }

    /// Everything done since the last reset, as a scenario file.
    pub fn recording(&self) -> Result<String, String> {
        if self.commands.len() > MAX_COMMANDS {
            return Err(format!(
                "More than {MAX_COMMANDS} commands. Reset to start a new recording"
            ));
        }
        Ok(scenario::record(
            self.seed,
            &self.commands,
            &self.engine.snapshot(),
        ))
    }

    fn control(&mut self, command: Value) -> Result<(), String> {
        self.engine.control(command.clone())?;
        // One past the limit marks the recording as incomplete without growing forever.
        if self.commands.len() <= MAX_COMMANDS {
            let mut step = command;
            step["at"] = json!(self.engine.time() as u64);
            self.commands.push(step);
        }
        Ok(())
    }

    fn play_due_steps(&mut self) {
        let Some(mut p) = self.playback.take() else {
            return;
        };
        let now = self.engine.time();
        while let Some(step) = p.scenario.steps.get(p.next).filter(|s| s.at as f64 <= now) {
            p.next += 1;
            let problem = match &step.action {
                Action::Command(command) => self.control(command.clone()).err(),
                Action::Expect(expect) => {
                    let problem = scenario::mismatch(expect, &self.engine.snapshot());
                    p.passed += usize::from(problem.is_none());
                    problem
                }
            };
            p.failures
                .extend(problem.map(|text| format!("{} s: {text}", step.at)));
        }
        self.playback = Some(p);
    }
}
