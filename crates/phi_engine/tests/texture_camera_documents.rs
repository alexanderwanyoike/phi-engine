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

#[test]
fn a_texture_camera_keeps_its_world_clip_plane_from_scene_and_prefab_files() {
    let plane = json!({"point": [1.0, 2.0, 0.0], "normal": [0.0, 0.0, -2.0]});
    let mut clipped = camera("map");
    clipped["texture_camera3d"]["clip_plane"] = plane.clone();
    let scene = json!({"version":19, "entities":[clipped.clone(), {"prefab":"prefabs/portal.pfb"}, camera("map")]});
    let prefab = json!({"version":19, "root":clipped});
    let project = load(
        scene,
        [("prefabs/portal.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap();
    let app = project.build_app(true).unwrap();
    let exported = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    let entities = exported["entities"].as_array().unwrap();
    assert_eq!(
        entities
            .iter()
            .filter(|node| node["texture_camera3d"]["clip_plane"] == plane)
            .count(),
        2
    );
    assert_eq!(
        entities
            .iter()
            .filter(|node| node["texture_camera3d"].get("clip_plane").is_none())
            .count(),
        1
    );
}

#[test]
fn an_invalid_clip_plane_gives_the_file_entity_and_bad_field() {
    let mut invalid = camera("map");
    invalid["texture_camera3d"]["clip_plane"] = json!({"point":[0,0,0],"normal":[0,0,0]});
    let scene = json!({"version":19,"entities":[invalid.clone()]});
    let scene_error = load(scene, BTreeMap::new()).unwrap_err().to_string();
    let prefab_error = load(
        json!({"version":19}),
        [(
            "prefabs/portal.pfb".to_owned(),
            json!({"version":19,"root":invalid}).to_string(),
        )]
        .into(),
    )
    .unwrap_err()
    .to_string();
    for (error, path) in [
        (scene_error, "scenes/main.scn"),
        (prefab_error, "prefabs/portal.pfb"),
    ] {
        for word in [path, "PortalCamera", "clip_plane.normal", "nonzero"] {
            assert!(error.contains(word), "{word:?} missing from {error}");
        }
    }
}

#[test]
fn an_invalid_clip_plane_does_not_replace_the_world() {
    use phi_core::World;
    use phi_scene::{load_scene_into_world, RenderTextureSize, RenderTextures, SceneDocument};
    let mut invalid = camera("map");
    invalid["texture_camera3d"]["clip_plane"] = json!({"point":[0,0,0],"normal":[0,0,0]});
    let document: SceneDocument =
        serde_json::from_value(json!({"version":19,"entities":[invalid]})).unwrap();
    let mut world = World::new();
    world.insert_resource(
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap(),
    );
    let existing = world.spawn();
    let error = load_scene_into_world(&mut world, &document)
        .unwrap_err()
        .to_string();
    assert!(error.contains("clip_plane.normal"), "{error}");
    assert!(world.is_alive(existing));
}
