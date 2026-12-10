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
    let scene = json!({"version": 19, "entities": [camera("missing")]});
    let err = load(scene, BTreeMap::new()).unwrap_err().to_string();
    for word in ["scenes/main.scn", "PortalCamera", "missing", "map"] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }

    let prefab = json!({"version": 19, "root": camera("missing")});
    let err = load(
        json!({"version": 19}),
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
    let scene = json!({"version":19, "entities":[camera("map")]});
    let prefab = json!({"version":19, "root":camera("map")});
    load(
        scene,
        [("prefabs/portal.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap();
}

#[test]
fn cameras_from_scene_and_prefab_entities_keep_their_named_targets_on_export() {
    let scene = json!({"version":19, "entities":[camera("map"), {"prefab":"prefabs/portal.pfb"}]});
    let prefab = json!({"version":19, "root":camera("map")});
    let project = load(
        scene,
        [("prefabs/portal.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap();
    let app = project.build_app(true).unwrap();
    let target = app
        .world
        .get_resource::<phi_scene::RenderTextures>()
        .unwrap()
        .get("map")
        .unwrap()
        .0;
    let cameras = app.world.query::<phi_scene::TextureCamera3D>();
    assert_eq!(cameras.len(), 2);
    for (_, camera) in cameras {
        assert_eq!(camera.target, target);
        assert_eq!(camera.order, 0);
        assert!(camera.active);
        assert_eq!(camera.fov_y_degrees, 50.0);
        assert_eq!(camera.near, 0.1);
        assert_eq!(camera.far, 200.0);
        assert_eq!(camera.clear, phi_scene::CameraClear::Sky);
    }
    let exported = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    let entities = exported["entities"].as_array().unwrap();
    assert_eq!(
        entities
            .iter()
            .filter(|node| node["texture_camera3d"]["target"] == "map")
            .count(),
        2
    );
}

#[test]
fn a_prepared_camera_cannot_be_loaded_against_different_names() {
    use phi_core::World;
    use phi_scene::{
        RenderTextureSize, RenderTextures, SceneDocument, SceneError, TextureCameraError,
    };
    let mut world = World::new();
    world.insert_resource(
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap(),
    );
    let entity = world.spawn();
    let doc: SceneDocument =
        serde_json::from_value(json!({"version":19, "entities":[camera("map")]})).unwrap();
    let prepared = doc.prepare(&mut world).unwrap();
    world.insert_resource(
        RenderTextures::new([("another".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap(),
    );
    assert!(matches!(
        prepared.load(&mut world),
        Err(SceneError::TextureCamera(
            TextureCameraError::PreparedMismatch
        ))
    ));
    assert!(world.is_alive(entity));
}
