//! Minimal WebAssembly interface for the browser demo. JSON in, JSON out, no generated bindings.
//!
//! Each call leaves UTF-8 JSON in the output buffer: read `output_len()` bytes at the returned address.
use crate::scenario::Scenario;
use crate::session::Session;
use serde_json::{json, Value};
use std::cell::RefCell;

struct Page {
    session: Session,
    input: Vec<u8>,
    output: Vec<u8>,
}
impl Page {
    fn respond(&mut self, value: Value) -> *const u8 {
        self.output = value.to_string().into_bytes();
        self.output.as_ptr()
    }
}

thread_local! {
    // Same default seed as the server.
    static PAGE: RefCell<Page> = RefCell::new(Page {
        session: Session::new(42),
        input: Vec::new(),
        output: Vec::new(),
    });
}

/// Reserve `len` bytes for a command and return their address.
#[no_mangle]
pub extern "C" fn input(len: usize) -> *mut u8 {
    PAGE.with_borrow_mut(|p| {
        p.input = vec![0; len];
        p.input.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn output_len() -> usize {
    PAGE.with_borrow(|p| p.output.len())
}

#[no_mangle]
pub extern "C" fn tick() -> *const u8 {
    PAGE.with_borrow_mut(|p| {
        p.session.tick();
        let s = p.session.snapshot();
        p.respond(s)
    })
}

/// Everything done since the last reset, as a scenario file.
#[no_mangle]
pub extern "C" fn save_scenario() -> *const u8 {
    PAGE.with_borrow_mut(|p| match p.session.recording() {
        Ok(file) => {
            p.output = file.into_bytes();
            p.output.as_ptr()
        }
        Err(error) => p.respond(json!({ "error": error })),
    })
}

/// Play the scenario file in the input buffer. Responds like `control`.
#[no_mangle]
pub extern "C" fn open_scenario() -> *const u8 {
    PAGE.with_borrow_mut(|p| {
        let result = std::str::from_utf8(&p.input)
            .map_err(|e| e.to_string())
            .and_then(Scenario::parse);
        let reply = match result {
            Ok(scenario) => {
                p.session.open(scenario);
                p.session.snapshot()
            }
            Err(error) => json!({ "error": error }),
        };
        p.respond(reply)
    })
}

/// Apply the command in the input buffer. Responds with a snapshot or `{"error":...}`.
#[no_mangle]
pub extern "C" fn control() -> *const u8 {
    PAGE.with_borrow_mut(|p| {
        let result = serde_json::from_slice(&p.input)
            .map_err(|e| e.to_string())
            .and_then(|command| p.session.apply(command));
        let reply = match result {
            Ok(_) => p.session.snapshot(),
            Err(error) => json!({ "error": error }),
        };
        p.respond(reply)
    })
}
