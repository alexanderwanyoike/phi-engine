use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::{json, Value};

fn load(scene: Value, prefabs: BTreeMap<String, String>) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'View layers'\n[render]\nview_layers = ['portal']\n[render_textures.map]\nsize = [64, 64]\n",
        [("scenes/main.scn".to_owned(), scene.to_string())].into(),
        prefabs,
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

#[test]
fn entity_view_layers_load_from_scenes_and_prefabs_and_export_as_names() {
    let scene = json!({
        "version":19,
        "entities":[
            {"name":"Portal", "view_layer":"portal"},
            {"name":"Default"},
            {"name":"Explicit", "view_layer":"default"},
            {"prefab":"prefabs/layer.pfb"}
        ]
    });
    let prefab = json!({"version":19,"root":{"name":"Prefab portal","view_layer":"portal"}});
    let project = load(
        scene,
        [("prefabs/layer.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap();
    let app = project.build_app(true).unwrap();
    let doc = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    let entities = doc["entities"].as_array().unwrap();
    for (name, expected) in [
        ("Portal", Some("portal")),
        ("Default", None),
        ("Explicit", Some("default")),
        ("Prefab portal", Some("portal")),
    ] {
        let entity = entities.iter().find(|node| node["name"] == name).unwrap();
        assert_eq!(entity.get("view_layer").and_then(Value::as_str), expected);
    }
}

#[test]
fn unknown_entity_view_layers_name_the_file_entity_and_known_layers() {
    let invalid = json!({"name":"Wrong layer","view_layer":"missing"});
    let scene = json!({"version":19,"entities":[{"children":[invalid.clone()]}]});
    let err = load(scene, BTreeMap::new()).unwrap_err().to_string();
    for word in [
        "scenes/main.scn",
        "Wrong layer",
        "missing",
        "portal",
        "default",
    ] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }

    let prefab = json!({"version":19,"root":{"children":[invalid]}});
    let err = load(
        json!({"version":19}),
        [("prefabs/layer.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap_err()
    .to_string();
    for word in [
        "prefabs/layer.pfb",
        "Wrong layer",
        "missing",
        "portal",
        "default",
    ] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }
}

#[test]
fn a_prepared_entity_layer_cannot_be_loaded_against_different_names() {
    use phi_core::World;
    use phi_scene::{SceneDocument, ViewLayerNames};

    let mut world = World::new();
    world.insert_resource(ViewLayerNames::new(vec!["portal".to_owned()]).unwrap());
    let entity = world.spawn();
    let doc: SceneDocument =
        serde_json::from_value(json!({"version":19,"entities":[{"view_layer":"portal"}]})).unwrap();
    let prepared = doc.prepare(&mut world).unwrap();
    world.insert_resource(ViewLayerNames::new(vec!["other".to_owned()]).unwrap());
    assert!(prepared.load(&mut world).is_err());
    assert!(world.is_alive(entity));
}

#[test]
fn unknown_model_view_layers_name_the_model_and_file_before_asset_load() {
    let model = json!({"model":"assets/body.glb","name":"Model","view_layer":"missing"});
    let err = load(
        json!({"version":19,"entities":[model.clone()]}),
        BTreeMap::new(),
    )
    .unwrap_err()
    .to_string();
    for word in ["scenes/main.scn", "Model", "missing", "portal", "default"] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }
    let prefab = json!({"version":19,"root":model});
    let err = load(
        json!({"version":19}),
        [("prefabs/body.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap_err()
    .to_string();
    for word in ["prefabs/body.pfb", "Model", "missing", "portal", "default"] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }
}

fn main_2d(layers: Value) -> Value {
    json!({"position":[0,0],"half_height":12,"clear_color":phi_core::Color::BLACK,"layers":layers})
}

fn main_3d(layers: Value) -> Value {
    json!({"position":[0,0,4],"target":[0,0,0],"up":[0,1,0],
        "fov_y_degrees":50,"near":0.1,"far":200,"layers":layers})
}

fn texture_camera(name: &str, layers: Value) -> Value {
    json!({
        "name":name,
        "transform3d":{"position":[0,0,4],"rotation":[0,0,0,1],"scale":[1,1,1]},
        "texture_camera3d":{"target":"map","layers":layers}
    })
}

#[test]
fn camera_layers_round_trip_as_names_and_camera_moves_keep_the_masks() {
    use phi_scene::{apply_scene_command, SceneCommand};

    let scene = json!({
        "version":19,
        "camera2d":main_2d(json!(["portal"])),
        "camera3d":main_3d(json!(["portal","default"])),
        "entities":[texture_camera("Empty",json!([])),{"prefab":"prefabs/map.pfb"}]
    });
    let prefab = json!({"version":19,"root":texture_camera("Portal",json!(["portal"]))});
    let project = load(
        scene,
        [("prefabs/map.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap();
    let mut app = project.build_app(true).unwrap();
    let result = apply_scene_command(
        &mut app.world,
        SceneCommand::SetCamera2D {
            x: Some(1.0),
            y: None,
            half_height: None,
            layers: None,
        },
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(result).unwrap()["layers"],
        json!(["portal"])
    );
    let result = apply_scene_command(
        &mut app.world,
        SceneCommand::SetCamera3D {
            position: Some([1.0, 2.0, 3.0]),
            target: None,
            fov_y_degrees: None,
            layers: None,
        },
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(result).unwrap()["layers"],
        json!(["default", "portal"])
    );

    let exported = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["camera2d"]["layers"], json!(["portal"]));
    assert_eq!(exported["camera3d"]["layers"], json!(["default", "portal"]));
    let entities = exported["entities"].as_array().unwrap();
    for (name, layers) in [("Empty", json!([])), ("Portal", json!(["portal"]))] {
        let entity = entities.iter().find(|node| node["name"] == name).unwrap();
        assert_eq!(entity["texture_camera3d"]["layers"], layers);
    }
}

#[test]
fn camera_layer_errors_name_the_file_and_field() {
    for (field, camera) in [
        ("camera2d", main_2d(json!(["missing"]))),
        ("camera3d", main_3d(json!(["missing"]))),
    ] {
        let mut scene = json!({"version":19});
        scene[field] = camera;
        let err = load(scene, BTreeMap::new()).unwrap_err().to_string();
        for word in [
            "scenes/main.scn",
            field,
            "layers",
            "missing",
            "portal",
            "default",
        ] {
            assert!(err.contains(word), "{word:?} missing in {err}");
        }
    }
    let camera = texture_camera("Wrong camera", json!(["missing"]));
    let scene = json!({"version":19,"entities":[camera.clone()]});
    let err = load(scene, BTreeMap::new()).unwrap_err().to_string();
    for word in [
        "scenes/main.scn",
        "Wrong camera",
        "layers",
        "missing",
        "portal",
        "default",
    ] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }
    let prefab = json!({"version":19,"root":camera});
    let err = load(
        json!({"version":19}),
        [("prefabs/map.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap_err()
    .to_string();
    for word in [
        "prefabs/map.pfb",
        "Wrong camera",
        "layers",
        "missing",
        "portal",
        "default",
    ] {
        assert!(err.contains(word), "{word:?} missing in {err}");
    }
}

#[test]
fn all_camera_layers_use_the_default_file_form() {
    let scene = json!({
        "version":19,
        "camera2d":main_2d(json!("all")),
        "camera3d":main_3d(json!("all")),
        "entities":[texture_camera("All",json!("all"))]
    });
    let app = load(scene, BTreeMap::new())
        .unwrap()
        .build_app(true)
        .unwrap();
    let exported = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    assert!(exported["camera2d"].get("layers").is_none());
    assert!(exported["camera3d"].get("layers").is_none());
    assert!(exported["entities"][0]["texture_camera3d"]
        .get("layers")
        .is_none());
}
