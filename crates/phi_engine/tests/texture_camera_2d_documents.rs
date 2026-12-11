use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::{json, Value};

fn load(scene: Value, prefabs: BTreeMap<String, String>) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Views'\n[render]\nview_layers = ['icons']\n[render_textures.map]\nsize = [64, 64]\n",
        [("scenes/main.scn".to_owned(), scene.to_string())].into(),
        prefabs,
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

fn camera(target: &str) -> Value {
    json!({
        "name": "Map camera",
        "transform2d": {"position":[2,3], "rotation":0,"scale":[1,1],"z":0},
        "texture_camera2d": {"target":target,"order":-2,"half_height":4.0,"clear_color":{"r":0.1,"g":0.2,"b":0.3,"a":1.0},"layers":["icons"]}
    })
}

#[test]
fn scene_and_prefab_2d_texture_cameras_keep_their_named_fields() {
    let entity = camera("map");
    let prefab = json!({"version":19,"root":entity.clone()});
    let doc = json!({"version":19,"entities":[entity,{"prefab":"prefabs/map.pfb"},{"name":"Default camera","texture_camera2d":{"target":"map"}}]});
    let app = load(
        doc,
        [("prefabs/map.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    let exported = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    let cameras: Vec<_> = exported["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| &node["texture_camera2d"])
        .collect();
    for camera in &cameras[..2] {
        assert_eq!(camera["target"], "map");
        assert_eq!(camera["order"], -2);
        assert_eq!(camera["active"], true);
        assert_eq!(camera["half_height"], 4.0);
        assert_eq!(camera["layers"], json!(["icons"]));
        assert!((camera["clear_color"]["g"].as_f64().unwrap() - 0.2).abs() < 0.0001);
    }
    assert_eq!(cameras[2]["half_height"], 12.0);
    assert_eq!(
        cameras[2]["clear_color"],
        serde_json::to_value(phi_scene::Camera2D::default().clear_color).unwrap()
    );
    assert!(cameras[2].get("layers").is_none());
}

#[test]
fn bad_2d_camera_names_and_projection_give_file_entity_and_field_errors() {
    for (field, value, expected) in [
        ("target", json!("missing"), "map"),
        ("layers", json!(["missing"]), "icons"),
        ("half_height", json!(0), "above 0"),
    ] {
        let mut node = camera("map");
        node["texture_camera2d"][field] = value;
        let scene_error = load(
            json!({"version":19,"entities":[node.clone()]}),
            BTreeMap::new(),
        )
        .unwrap_err()
        .to_string();
        let prefab_error = load(
            json!({"version":19}),
            [(
                "prefabs/map.pfb".to_owned(),
                json!({"version":19,"root":node}).to_string(),
            )]
            .into(),
        )
        .unwrap_err()
        .to_string();
        for (error, path) in [
            (scene_error, "scenes/main.scn"),
            (prefab_error, "prefabs/map.pfb"),
        ] {
            for part in [path, "Map camera", "texture_camera2d", expected] {
                assert!(error.contains(part), "{part:?} missing from {error}");
            }
        }
    }
}
