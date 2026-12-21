use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::json;

fn load(settings: &str) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Buses'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), "{}".to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

#[test]
fn a_project_names_two_buses_with_their_start_volumes() {
    let project = load("[audio.buses]\nmusic = { volume = 0.8 }\neffects = {}\n").unwrap();
    let manifest = serde_json::to_value(&project.manifest).unwrap();
    let buses = &manifest["audio"]["buses"];
    assert_eq!(
        buses.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["effects", "music"]
    );
    let volume = |bus: &str| buses[bus]["volume"].as_f64().unwrap() as f32;
    assert_eq!((volume("music"), volume("effects")), (0.8, 1.0));
}

#[test]
fn a_project_with_no_audio_table_has_no_buses() {
    let manifest = serde_json::to_value(&load("").unwrap().manifest).unwrap();
    assert_eq!(manifest["audio"], json!({ "buses": {} }));
}
