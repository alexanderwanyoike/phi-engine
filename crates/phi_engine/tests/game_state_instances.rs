//! The recorded state of a prefab that a scene places more than once.

use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{GameState, LoadedProject};
use phi_script::ScriptSource;
use serde_json::json;

fn two_stands() -> GameState {
    let manifest = "[project]\nname = 'Stands'\nentry_scene = 'scenes/main.scn'\n";
    let stand = |name: &str, x: f32| json!({"prefab": "prefabs/stand.pfb", "name": name, "transform3d": {"position": [x, 0.0, 0.0]}});
    let scene = json!({"version": 23, "entities": [stand("StandA", 1.0), stand("StandB", 5.0)]});
    let prefab = json!({"version": 23, "root": {"name": "Stand", "children": [
        {"name": "Base", "transform3d": {
            "position": [0.0, 2.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]
        }}
    ]}});
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    let project = LoadedProject::from_sources(
        manifest,
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::from([("prefabs/stand.pfb".to_owned(), prefab.to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap();
    GameState::of(&project.build_app(true).unwrap().world)
}

#[test]
fn the_state_has_the_part_of_each_instance_by_the_name_of_the_instance() {
    let state = two_stands();

    assert_eq!(state.positions.get("StandA/Base"), Some(&[1.0, 2.0, 0.0]));
    assert_eq!(state.positions.get("StandB/Base"), Some(&[5.0, 2.0, 0.0]));
    assert_eq!(state.world_transforms3d["StandA/Base"][9], 1.0);
    assert_eq!(state.world_transforms3d["StandB/Base"][9], 5.0);
    assert!(!state.positions.contains_key("Base"));
}

#[test]
fn the_unique_names_of_the_instances_stay_plain() {
    let state = two_stands();

    assert_eq!(state.positions.get("StandA"), Some(&[1.0, 0.0, 0.0]));
    assert_eq!(state.positions.get("StandB"), Some(&[5.0, 0.0, 0.0]));
}
