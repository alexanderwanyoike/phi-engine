use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D};
use phi_engine::{LoadedProject, ProjectError};
use phi_scene::CollisionLayerNames;
use phi_script::ScriptSource;
use serde_json::{json, Value};

const LAYERS: &str = "[physics]\nlayers = ['world', 'props']\n";

fn falling_boxes(mask: &[&str]) -> Value {
    json!({
        "version": 5,
        "entities": [
            {
                "name": "Floor",
                "transform3d": {"position": [0, -0.5, 0], "rotation": [0, 0, 0, 1], "scale": [8, 1, 8]},
                "collider3d": {"layers": ["world"]}
            },
            {
                "name": "Passing box",
                "transform3d": {"position": [-2, 4, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
                "body": {"kind": "dynamic"},
                "collider3d": {"layers": ["props"], "mask": mask}
            },
            {
                "name": "Resting box",
                "transform3d": {"position": [2, 4, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
                "body": {"kind": "dynamic"},
                "collider3d": {"layers": ["props"], "mask": ["world"]}
            }
        ]
    })
}

fn load(settings: &str, scene: Value) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Collision layers'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

fn height(app: &App, name: &str) -> f32 {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .expect("named collider");
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
        .y
}

#[test]
fn collision_requires_both_masks_to_allow_the_other_layer() {
    let mut app = load(LAYERS, falling_boxes(&[]))
        .expect("manifest and scene use configured layers")
        .build_app(true)
        .unwrap();
    let layers = &app.world.get_resource::<CollisionLayerNames>().unwrap().0;
    assert_eq!(layers, &["world", "props"]);
    app.step_frames(180, 1.0 / 60.0);
    assert!(height(&app, "Passing box") < -2.0);
    assert!((height(&app, "Resting box") - 0.5).abs() < 0.02);
}

#[test]
fn a_project_error_names_the_layer_and_its_scene_path() {
    let error = load(LAYERS, falling_boxes(&["ghost"]))
        .expect_err("a scene cannot use an unknown layer")
        .to_string();
    assert!(error.contains("ghost"), "{error}");
    assert!(error.contains("scenes/main.scn"), "{error}");
    assert!(
        error.contains("$.entities[1].collider3d.mask[0]"),
        "{error}"
    );
}
