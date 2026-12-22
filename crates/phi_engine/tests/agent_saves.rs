//! A script and an agent see the saves of each other.
#![cfg(feature = "live_tools")]

use std::path::Path;

use phi_core::App;
use phi_engine::rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

#[path = "support/save_app.rs"]
mod save_app;
use save_app::{build, report, script_error, DT};

fn call(app: &mut App, method: &str, params: Value) -> Value {
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    RpcDispatcher::new(64, 64, folder)
        .dispatch(app, method, params)
        .unwrap_or_else(|error| panic!("{method} failed: {error}"))
}

#[test]
fn a_script_loads_the_data_of_an_agent_one_step_later() {
    let mut app = build("WatchState", &json!({ "level": 0 }));
    app.tick(DT);
    assert_eq!(report(&app, "states 1")["data"]["level"], 1);

    let save = json!({ "file": "progress", "version": 1, "data": { "level": 6, "times": [2] } });
    call(&mut app, "saves.write", save);
    app.tick(DT);

    assert_eq!(script_error(&app), None);
    let seen = report(&app, "states 2");
    assert_eq!(seen["data"], json!({ "level": 6, "times": [2] }));
    assert_eq!(seen["slots"], json!(["main"]));

    call(&mut app, "saves.delete", json!({ "file": "progress" }));
    app.tick(DT);
    assert_eq!(report(&app, "states 3")["data"]["level"], 1);
    assert_eq!(report(&app, "states 3")["slots"], json!([]));
}

#[test]
fn an_agent_reads_the_data_that_a_script_saved() {
    let mut app = build("WatchState", &json!({ "level": 4 }));
    app.tick(DT);

    let save = call(&mut app, "saves.read", json!({ "file": "progress" }));

    assert_eq!(save["data"], json!({ "level": 4, "times": [] }));
    assert_eq!(save["state"], "saved");
}
