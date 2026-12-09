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
        "version": 7,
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
    let layers = app.world.get_resource::<CollisionLayerNames>().unwrap();
    assert_eq!(layers.names(), &["world", "props"]);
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
    assert!(error.contains("entities[1].collider3d.mask[0]"), "{error}");
}

#[test]
fn a_project_accepts_all_32_collision_layer_bits() {
    let names: Vec<_> = (0..32).map(|index| format!("layer{index}")).collect();
    let settings = format!("[physics]\nlayers = {}\n", json!(names));
    let project = load(&settings, json!({"version": 7, "entities": []})).unwrap();
    let layers = &project.manifest.physics.layers;
    assert_eq!(layers.bit("layer0"), Some(1));
    assert_eq!(layers.bit("layer31"), Some(1 << 31));
    assert_eq!(layers.bits(layers.names()), Ok(u32::MAX));
}

#[test]
fn a_project_refuses_invalid_collision_layer_names() {
    let too_many: Vec<_> = (0..33).map(|index| format!("layer{index}")).collect();
    for (names, expected) in [
        (json!([]), "1 to 32 names"),
        (json!(too_many), "1 to 32 names"),
        (json!([""]), "empty name"),
        (json!(["world", "world"]), "duplicate"),
    ] {
        let settings = format!("[physics]\nlayers = {names}\n");
        let error = load(&settings, json!({"version": 7, "entities": []}))
            .expect_err("invalid layer names")
            .to_string();
        assert!(
            error.contains("physics.layers") && error.contains(expected),
            "{error}"
        );
    }
}

#[test]
fn a_script_spawn_refuses_an_unknown_layer_at_the_call() {
    use phi_scene::Collider3D;

    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/collision_layers/scripts/index.ts");
    let scene = json!({
        "version": 7,
        "entities": [{"scripts": [{"component": "LayerSpawner", "props": {}}]}]
    });
    let mut app = LoadedProject::from_sources(
        &format!("[project]\nname = 'Script collision layers'\n{LAYERS}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    app.tick(1.0 / 60.0);

    let entities = app.world.query::<Name>();
    assert!(
        !entities
            .iter()
            .any(|(_, name)| name.0 == "Invalid collider"),
        "the spawn must throw before it makes an entity"
    );
    assert!(
        entities
            .iter()
            .any(|(_, name)| name.0.contains("ghost") && name.0.contains("collider3d.layers")),
        "the caught error names the bad layer and its place"
    );
    assert!(
        entities
            .iter()
            .any(|(_, name)| name.0.contains("collider3d") && name.0.contains("It got null")),
        "the collider options error names the rejected value"
    );
    assert!(
        entities
            .iter()
            .any(|(_, name)| name.0.contains("both collider2d and collider3d")),
        "the conflicting collider error names both fields"
    );
    let (valid, _) = entities
        .iter()
        .find(|(_, name)| name.0 == "Valid collider")
        .unwrap();
    let collider = app.world.get_component::<Collider3D>(*valid).unwrap();
    assert_eq!(collider.layers, ["world"]);
    assert_eq!(collider.mask, Some(vec!["props".to_owned()]));
}
