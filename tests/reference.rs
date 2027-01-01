//! Replays tests/reference.json. The browser demo replays the same file in ui/test/demo.mjs,
//! so both must produce identical readings.
//! After an intended model change: UPDATE_REFERENCE=1 cargo test --test reference
use karkhana_simulator::session::Session;
use serde_json::{json, Value};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/reference.json");

#[test]
fn matches_reference_run() {
    let mut file: Value = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    let mut session = Session::new(42);
    let mut snapshots = vec![session.snapshot()];
    for step in file["steps"].as_array().unwrap() {
        if let Some(ticks) = step["ticks"].as_u64() {
            for _ in 0..ticks {
                session.tick();
            }
        } else {
            session.apply(step.clone()).unwrap();
        }
        snapshots.push(session.snapshot());
    }
    if std::env::var_os("UPDATE_REFERENCE").is_some() {
        file["snapshots"] = json!(snapshots);
        std::fs::write(FILE, serde_json::to_string(&file).unwrap() + "\n").unwrap();
        return;
    }
    let expected = file["snapshots"].as_array().unwrap();
    assert_eq!(snapshots.len(), expected.len());
    for (i, (actual, expected)) in snapshots.iter().zip(expected).enumerate() {
        assert_eq!(actual, expected, "snapshot {i}");
    }
}
