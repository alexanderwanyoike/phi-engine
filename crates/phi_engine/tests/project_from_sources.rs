//! Loads a project from text in memory, as the web build does.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use phi_core::App;
use phi_engine::{LoadedProject, ProjectError};
use phi_scene::export_scene;
use phi_script::{ScriptRuntime, ScriptSource};

const ENTRY_SCENE: &str = "scenes/main.scene.json";

fn lampwarden() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden")
}

fn read(path: &str) -> String {
    fs::read_to_string(lampwarden().join(path)).unwrap()
}

fn scripts() -> ScriptSource {
    ScriptSource::Watched(lampwarden().join("scripts/index.ts"))
}

/// Runs one second of the game, and gives the entities as scene JSON.
fn run_one_second(project: &LoadedProject) -> serde_json::Value {
    let mut app: App = project.build_app(true).unwrap();
    app.startup();
    app.step_frames(60, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    serde_json::to_value(export_scene(&app.world)).unwrap()
}

#[test]
fn a_project_from_text_builds_the_same_app_as_the_project_folder() {
    let scenes = BTreeMap::from([(ENTRY_SCENE.to_owned(), read(ENTRY_SCENE))]);
    let from_text =
        LoadedProject::from_sources(&read("phi.toml"), scenes, BTreeMap::new(), scripts()).unwrap();
    let from_folder = LoadedProject::load(lampwarden()).unwrap();

    assert_eq!(run_one_second(&from_text), run_one_second(&from_folder));
}

#[test]
fn a_project_without_its_entry_scene_names_the_missing_file() {
    let error = LoadedProject::from_sources(
        &read("phi.toml"),
        BTreeMap::new(),
        BTreeMap::new(),
        scripts(),
    )
    .expect_err("the entry scene is missing");

    assert!(
        matches!(&error, ProjectError::MissingScene(path) if path == ENTRY_SCENE),
        "{error}"
    );
}
