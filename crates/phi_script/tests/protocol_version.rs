//! Tests that Rust stops the scripts of a `phi-engine` package with another script protocol.

#[path = "support/reload.rs"]
mod reload;

use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

use phi_core::{App, Name};
use phi_scene::ScenePlugin;
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn run_fixture(fixture: &str) -> App {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.js");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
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
             script protocol 34. Run `yarn add phi-engine@{version}` in the game folder, or \
             update phi to the version of the package. Then start the game again."
        )
    );
    expect_stopped(&app);
}

#[test]
fn a_package_of_the_previous_protocol_stops_the_scripts() {
    let app = run_fixture("previous_protocol");
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        last_error(&app),
        format!(
            "The phi-engine package uses script protocol 33, but this phi ({version}) uses \
             script protocol 34. Run `yarn add phi-engine@{version}` in the game folder, or \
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
            "The phi-engine package sets no script protocol version, but this phi ({version}) \
             uses script protocol 34. Run `yarn add phi-engine@{version}` in the game folder, or \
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
             script protocol 34. Run `yarn add phi-engine@{version}` in the game folder, or \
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

#[test]
fn a_reload_with_another_protocol_version_stops_the_old_scripts() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("protocol_reload");
    fs::create_dir_all(&folder).unwrap();
    let entry_file = folder.join("index.js");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/other_protocol/index.js");
    let other_protocol = fs::read_to_string(fixture).unwrap();
    let this_protocol =
        other_protocol.replace("__phiProtocolVersion = 999", "__phiProtocolVersion = 34");
    fs::write(&entry_file, this_protocol).unwrap();

    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file.clone())));
    app.step_frames(3, 1.0 / 60.0);
    assert!(spawned_while_running(&app) > 0, "the scripts did not run");

    fs::write(&entry_file, other_protocol).unwrap();
    File::options()
        .write(true)
        .open(&entry_file)
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
    reload::wait(&mut app);
    app.step_frames(3, 1.0 / 60.0);
    expect_stopped(&app);
}
