//! Scenario files: a seed, timed commands and checks. See docs/scenarios.md.
use crate::engine::Engine;
use serde_json::{json, Value};

pub const MAX_STEPS: usize = 5000;
const MAX_SECONDS: u64 = 86_400;

pub enum Action {
    Command(Value),
    Expect(Value),
}
pub struct Step {
    pub at: u64,
    pub action: Action,
}
pub struct Scenario {
    pub name: String,
    pub seed: u64,
    pub steps: Vec<Step>,
}

fn machine<'a>(snapshot: &'a Value, id: &Value) -> Option<&'a Value> {
    snapshot["machines"]
        .as_array()?
        .iter()
        .find(|m| m["id"] == *id)
}
fn reading(machine: &Value, key: &Value) -> Option<f64> {
    machine["metrics"]
        .as_array()?
        .iter()
        .find(|m| m["key"] == *key)?["value"]
        .as_f64()
}

/// Reject misspelled fields, so that a typo cannot turn into a check that always passes.
fn validate(expect: &Value, plant: &Value) -> Result<(), String> {
    let fields = expect.as_object().ok_or("\"expect\" must be an object")?;
    for (key, value) in fields {
        let valid = match key.as_str() {
            "outage" | "running" | "fault" => value.is_boolean(),
            "machine" | "alarm" | "metric" => value.is_string(),
            "above" | "below" => value.is_number(),
            _ => return Err(format!("unknown field \"{key}\" in \"expect\"")),
        };
        if !valid {
            return Err(format!("wrong type for \"{key}\" in \"expect\""));
        }
    }
    let has = |key| fields.contains_key(key);
    if has("outage") {
        return match fields.len() {
            1 => Ok(()),
            _ => Err("check \"outage\" in a step of its own".into()),
        };
    }
    let found = machine(plant, &expect["machine"]).ok_or("unknown or missing machine")?;
    if has("metric") != (has("above") || has("below")) {
        return Err("use \"metric\" together with \"above\" or \"below\"".into());
    }
    if has("metric") && reading(found, &expect["metric"]).is_none() {
        return Err(format!("unknown metric {}", expect["metric"]));
    }
    if fields.len() == 1 {
        return Err("nothing to check".into());
    }
    Ok(())
}

impl Scenario {
    pub fn parse(text: &str) -> Result<Self, String> {
        // Some Windows editors save a byte order mark.
        let file: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("not valid JSON: {e}"))?;
        let fields = file.as_object().ok_or("expected a JSON object")?;
        if let Some(key) = fields
            .keys()
            .find(|k| !["name", "seed", "steps"].contains(&k.as_str()))
        {
            return Err(format!("unknown field \"{key}\""));
        }
        let name = match fields.get("name") {
            None => "Untitled",
            Some(name) => name.as_str().ok_or("\"name\" must be text")?,
        };
        let seed = match fields.get("seed") {
            None => 42,
            Some(seed) => seed.as_u64().ok_or("\"seed\" must be a whole number")?,
        };
        let list = file["steps"].as_array().ok_or("\"steps\" must be a list")?;
        if list.is_empty() || list.len() > MAX_STEPS {
            return Err(format!("expected 1 to {MAX_STEPS} steps"));
        }
        let mut engine = Engine::new(seed);
        let plant = engine.snapshot();
        let mut steps: Vec<Step> = Vec::with_capacity(list.len());
        for (i, step) in list.iter().enumerate() {
            let fail = |message: String| format!("step {}: {message}", i + 1);
            let mut fields = step
                .as_object()
                .ok_or_else(|| fail("expected an object".into()))?
                .clone();
            let at = fields
                .remove("at")
                .and_then(|at| at.as_u64())
                .filter(|at| *at <= MAX_SECONDS)
                .ok_or_else(|| {
                    fail(format!(
                        "\"at\" must be a whole number of seconds up to {MAX_SECONDS}"
                    ))
                })?;
            if steps.last().is_some_and(|last| last.at > at) {
                return Err(fail("earlier than the step before it".into()));
            }
            let action = if let Some(expect) = fields.remove("expect") {
                if !fields.is_empty() {
                    return Err(fail("put commands and checks in separate steps".into()));
                }
                validate(&expect, &plant).map_err(fail)?;
                Action::Expect(expect)
            } else {
                let command = Value::Object(fields);
                engine.control(command.clone()).map_err(fail)?;
                Action::Command(command)
            };
            steps.push(Step { at, action });
        }
        Ok(Self {
            name: name.into(),
            seed,
            steps,
        })
    }

    pub fn checks(&self) -> usize {
        let is_check = |s: &&Step| matches!(s.action, Action::Expect(_));
        self.steps.iter().filter(is_check).count()
    }
}

/// Compare one validated check with a snapshot. Returns a description of every mismatch.
pub fn mismatch(expect: &Value, snapshot: &Value) -> Option<String> {
    if let Some(outage) = expect.get("outage") {
        let actual = &snapshot["outage"];
        return (actual != outage).then(|| format!("outage is {actual}, expected {outage}"));
    }
    let id = expect["machine"].as_str()?;
    let found = machine(snapshot, &expect["machine"])?;
    let mut wrong = Vec::new();
    for key in ["running", "fault", "alarm"] {
        if let Some(wanted) = expect.get(key) {
            if found[key] != *wanted {
                wrong.push(format!("{id} {key} is {}, expected {wanted}", found[key]));
            }
        }
    }
    if let (Some(key), Some(value)) = (expect["metric"].as_str(), reading(found, &expect["metric"]))
    {
        if expect["above"].as_f64().is_some_and(|limit| value <= limit) {
            wrong.push(format!(
                "{id} {key} is {value}, expected above {}",
                expect["above"]
            ));
        }
        if expect["below"].as_f64().is_some_and(|limit| value >= limit) {
            wrong.push(format!(
                "{id} {key} is {value}, expected below {}",
                expect["below"]
            ));
        }
    }
    (!wrong.is_empty()).then(|| wrong.join("; "))
}

/// Write a scenario that repeats `commands` and checks that the plant ends up as in `end`.
pub fn record(seed: u64, commands: &[Value], end: &Value) -> String {
    let at = end["time_s"].as_f64().unwrap_or(0.) as u64;
    let mut steps = commands.to_vec();
    steps.push(json!({"at": at, "expect": {"outage": end["outage"]}}));
    for m in end["machines"].as_array().into_iter().flatten() {
        steps.push(json!({"at": at, "expect": {
            "machine": m["id"], "running": m["running"], "fault": m["fault"], "alarm": m["alarm"]
        }}));
    }
    // One step per line keeps the file easy to read and edit.
    let lines: Vec<_> = steps.iter().map(|s| format!("    {s}")).collect();
    format!(
        "{{\n  \"name\": \"Recorded scenario\",\n  \"seed\": {seed},\n  \"steps\": [\n{}\n  ]\n}}\n",
        lines.join(",\n")
    )
}
