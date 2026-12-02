//! Tests that Rust stops the scripts of a `phi-engine` package with another script protocol.

use std::path::Path;

use phi_core::{App, Name};
use phi_scene::ScenePlugin;
use phi_script::{ScriptPlugin, ScriptRuntime};

fn run_fixture(fixture: &str) -> App {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.js");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(entry_file));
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

fn expect_stopped(app: &App) {
    let spawned = app
        .world
        .entities()
        .into_iter()
        .filter(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "still running")
        })
        .count();
    assert_eq!(spawned, 0, "the scripts continued after the error");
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

#[test]
fn scripts_without_the_runtime_get_the_register_components_hint() {
    let app = run_fixture("no_runtime");
    let error = last_error(&app);
    assert!(
        error.contains("did scripts/index.ts call registerComponents from phi-engine/scene?"),
        "the error does not give the hint: {error}"
    );
}
