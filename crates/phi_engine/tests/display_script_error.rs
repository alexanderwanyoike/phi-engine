//! The timer of a display change is in the engine, so a script cannot stop it.

use std::path::Path;

use phi_engine::render::{
    Confirm, DisplayChange, DisplayControl, DisplayPatch, RevertReason, WindowMode,
};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};

#[test]
fn the_old_window_mode_comes_back_after_a_script_error() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../phi_cli/tests/fixtures/screenshot_script_error");
    let read = |path: &str| std::fs::read_to_string(project.join(path)).unwrap();
    let mut app = LoadedProject::from_sources(
        &read("phi.toml"),
        [("scenes/main.scn".to_owned(), read("scenes/main.scn"))].into(),
        [].into(),
        [].into(),
        ScriptSource::Watched(project.join("scripts/index.ts")),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    app.world
        .get_resource_mut::<DisplayControl>()
        .expect("the game has a display control")
        .apply(&patch, Confirm::default())
        .unwrap();

    app.startup();
    app.step_frames(15 * 60, 1.0 / 60.0);

    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(scripts.first_error().is_some(), "no script failed");
    let display = app.world.get_resource::<DisplayControl>().unwrap();
    assert_eq!(
        display.change(),
        DisplayChange::Reverted {
            reason: RevertReason::Timeout
        }
    );
    assert_eq!(display.current().settings.window_mode, WindowMode::Windowed);
}
