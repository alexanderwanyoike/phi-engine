use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::{json, Value};

fn load(scene: Value, prefabs: BTreeMap<String, String>) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Views'\n[render_textures.map]\nsize = [64, 64]\n",
        [("scenes/main.scn".to_owned(), scene.to_string())].into(),
        prefabs,
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

fn camera(target: &str) -> Value {
    json!({
        "name": "PortalCamera",
        "transform3d": {"position": [0, 0, 4], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "texture_camera3d": {"target": target}
    })
}

#[test]
fn an_unknown_camera_target_names_the_file_entity_and_known_targets() {
    let scene = json!({"version": 18, "entities": [camera("missing")]});
    let err = load(scene, BTreeMap::new()).unwrap_err().to_string();
    for word in ["scenes/main.scn", "PortalCamera", "missing", "map"] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }

    let prefab = json!({"version": 18, "root": camera("missing")});
    let err = load(
        json!({"version": 18}),
        [("prefabs/portal.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap_err()
    .to_string();
    for word in ["prefabs/portal.pfb", "PortalCamera", "missing", "map"] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }
}

#[test]
fn scene_and_prefab_camera_documents_load_with_a_known_target() {
    let scene = json!({"version":18, "entities":[camera("map")]});
    let prefab = json!({"version":18, "root":camera("map")});
    load(
        scene,
        [("prefabs/portal.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap();
}
