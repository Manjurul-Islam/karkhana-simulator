use karkhana_simulator::{scenario::Scenario, session::Session};
use serde_json::{json, Value};

fn play(text: &str) -> (Session, Vec<Value>) {
    let scenario = Scenario::parse(text).unwrap();
    let mut session = Session::new(1);
    session.open(scenario);
    let mut snapshots = vec![session.snapshot()];
    while !session.finished() {
        session.tick();
        snapshots.push(session.snapshot());
    }
    (session, snapshots)
}

#[test]
fn examples_pass_and_repeat_exactly() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/scenarios");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let (session, first) = play(&text);
        assert!(
            session.failures().is_empty(),
            "{path:?} {:?}",
            session.failures()
        );
        assert_eq!(first, play(&text).1);
        count += 1;
    }
    assert_eq!(count, 3);
}

/// Speed, pauses and the seed must not change what a recording replays to.
#[test]
fn a_recording_replays_the_same_readings() {
    let mut live = Session::new(13);
    let mut act = |command: Value, ticks: usize| {
        live.apply(command).unwrap();
        for _ in 0..ticks {
            live.tick();
        }
    };
    act(json!({"speed":5}), 3);
    act(json!({"machine":"compressor","fault":true}), 7);
    act(json!({"paused":true}), 4);
    act(json!({"outage":true}), 2);
    act(json!({"paused":false}), 1);
    act(json!({"speed":20}), 2);
    act(json!({"outage":false}), 3);
    act(json!({"machine":"compressor","fault":false}), 0);
    act(json!({"machine":"etp","running":false}), 0);
    let file = live.recording().unwrap();
    let (mut replayed, _) = play(&file);
    assert!(replayed.failures().is_empty());
    let (a, b) = (live.snapshot(), replayed.snapshot());
    assert_eq!(a["time_s"], 155.0);
    assert_eq!(a["machines"], b["machines"]);
    assert_eq!(b["scenario"]["passed"], 7);
    // Recording a replay gives the same file again.
    assert_eq!(replayed.recording().unwrap(), file);
    // Reset goes back to the session's own seed, not the scenario's.
    replayed.apply(json!({"reset":true})).unwrap();
    assert_eq!(replayed.snapshot(), Session::new(1).snapshot());
}

#[test]
fn live_playback_hits_every_second_at_high_speed() {
    let text = r#"{"steps":[{"at":0,"outage":true},{"at":7,"expect":{"outage":false}},{"at":7,"outage":false},
        {"at":33,"expect":{"machine":"etp","metric":"ph","above":1,"below":14}}]}"#;
    let mut session = Session::new(42);
    session.open(Scenario::parse(text).unwrap());
    assert_eq!(session.snapshot()["outage"], true);
    session.apply(json!({"speed":20})).unwrap();
    session.tick();
    let s = session.snapshot();
    assert_eq!(s["scenario"]["finished"], false);
    assert_eq!(
        s["scenario"]["failures"][0],
        "7 s: outage is true, expected false"
    );
    session.tick();
    let s = session.snapshot();
    assert_eq!(s["scenario"]["finished"], true);
    assert_eq!(
        (&s["scenario"]["passed"], &s["scenario"]["failed"]),
        (&json!(1), &json!(1))
    );
}

#[test]
fn mistakes_are_reported_instead_of_ignored() {
    for (steps, message) in [
        (r#"[]"#, "1 to 5000 steps"),
        (r#"[{"outage":true}]"#, "step 1: \"at\""),
        (r#"[{"at":1.5,"outage":true}]"#, "step 1: \"at\""),
        (
            r#"[{"at":9,"outage":true},{"at":8,"outage":false}]"#,
            "step 2: earlier",
        ),
        (r#"[{"at":1,"speed":5}]"#, "step 1"),
        (
            r#"[{"at":1,"machine":"boilr","fault":true}]"#,
            "unknown machine",
        ),
        (
            r#"[{"at":1,"outage":true,"expect":{"outage":true}}]"#,
            "separate steps",
        ),
        (
            r#"[{"at":1,"expect":{"machine":"boiler"}}]"#,
            "nothing to check",
        ),
        (
            r#"[{"at":1,"expect":{"machine":"boiler","alrm":""}}]"#,
            "unknown field \"alrm\"",
        ),
        (
            r#"[{"at":1,"expect":{"machine":"boiler","metric":"ph","above":1}}]"#,
            "unknown metric",
        ),
        (
            r#"[{"at":1,"expect":{"machine":"boiler","metric":"temp_c"}}]"#,
            "together with",
        ),
        (
            r#"[{"at":1,"expect":{"machine":"boiler","running":"yes"}}]"#,
            "wrong type",
        ),
    ] {
        let error = Scenario::parse(&format!("{{\"steps\":{steps}}}"))
            .err()
            .unwrap();
        assert!(error.contains(message), "{steps}: {error}");
    }
    assert!(Scenario::parse("nope").is_err());
    assert!(Scenario::parse(r#"{"sede":1,"steps":[{"at":1,"outage":true}]}"#).is_err());
}

#[test]
fn recordings_have_a_limit() {
    let mut session = Session::new(1);
    for _ in 0..6000 {
        session.apply(json!({"outage":true})).unwrap();
    }
    assert!(session.recording().is_err());
    session.apply(json!({"reset":true})).unwrap();
    assert!(Scenario::parse(&session.recording().unwrap()).is_ok());
}
