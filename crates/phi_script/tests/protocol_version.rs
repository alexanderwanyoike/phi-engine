//! Tests that Rust stops the scripts of a `phi-engine` package with another script protocol,
//! and only then.

use std::path::Path;

use phi_core::{App, Name};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime};

fn run_fixture(fixture: &str) -> App {
    run_entry(fixture, "index.js", |_| {})
}

/// Runs three frames of the scripts in a fixture folder, after `prepare` adds entities.
fn run_entry(fixture: &str, entry: &str, prepare: impl FnOnce(&mut App)) -> App {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join(entry);
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(entry_file));
    prepare(&mut app);
    app.step_frames(3, 1.0 / 60.0);
    app
}

fn last_error(app: &App) -> &str {
    app.world
        .get_resource::<ScriptRuntime>()
        .expect("a script runtime")
        .last_error()
        .expect("the scripts did not stop with an error")
}

fn spawned_while_running(app: &App) -> usize {
    app.world
        .entities()
        .into_iter()
        .filter(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "still running")
        })
        .count()
}

fn expect_stopped(app: &App) {
    assert_eq!(
        spawned_while_running(app),
        0,
        "the scripts continued after the error"
    );
}

#[test]
fn a_package_with_another_protocol_version_stops_the_scripts() {
    let app = run_fixture("other_protocol");
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        last_error(&app),
        format!(
            "The phi-engine package uses script protocol 999, but this phi ({version}) uses \
             script protocol 1. Run `yarn add phi-engine@{version}` in the game folder, or \
             update phi to the version of the package. Then start the game again."
        )
    );
    expect_stopped(&app);
}

#[test]
fn a_package_without_a_protocol_version_stops_the_scripts() {
    let app = run_fixture("no_protocol");
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        last_error(&app),
        format!(
            "The phi-engine package sends no script protocol version, but this phi ({version}) \
             uses script protocol 1. Run `yarn add phi-engine@{version}` in the game folder, or \
             update phi to the version of the package. Then start the game again."
        )
    );
    expect_stopped(&app);
}

#[test]
fn a_command_that_rust_cannot_read_in_the_first_step_does_not_stop_the_scripts() {
    let app = run_fixture("unreadable_first_step");
    assert!(
        last_error(&app).starts_with("JavaScript runtime error: invalid runtime command payload"),
        "the first step did not fail on the command: {}",
        last_error(&app)
    );
    assert!(
        spawned_while_running(&app) > 0,
        "the scripts stopped after the first step"
    );
}

#[test]
fn a_first_step_that_json_cannot_hold_does_not_stop_the_scripts() {
    let app = run_entry("unserializable_start", "index.ts", |app| {
        let entity = app.world.spawn();
        app.world.insert_component(
            entity,
            ScriptComponents(vec![ScriptAttachment {
                component: "UnserializableStart".to_string(),
                props: serde_json::Map::new(),
            }]),
        );
    });
    assert!(
        spawned_while_running(&app) > 0,
        "the scripts stopped after the first step: {}",
        last_error(&app)
    );
}

#[test]
fn rust_checks_the_protocol_version_before_the_first_step() {
    let app = run_fixture("throwing_step");
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        last_error(&app),
        format!(
            "The phi-engine package uses script protocol 999, but this phi ({version}) uses \
             script protocol 1. Run `yarn add phi-engine@{version}` in the game folder, or \
             update phi to the version of the package. Then start the game again."
        )
    );
}
