use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_script::ScriptSource;
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

fn scene(with_script: bool) -> Value {
    let scripts = if with_script {
        json!([{"component": "PhysicsPoseProbe", "props": {}}])
    } else {
        json!([])
    };
    json!({
        "version": 5,
        "entities": [
            {
                "name": "Floor",
                "transform3d": {"position": [0, -0.5, 0], "rotation": [0, 0, 0, 1], "scale": [8, 1, 8]},
                "collider3d": {}
            },
            {
                "name": "Crate",
                "transform3d": {"position": [2, 4, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
                "body": {"kind": "dynamic"},
                "collider3d": {},
                "mesh3d": {
                    "shape": "cube",
                    "material": {
                        "albedo": {"r": 0.25, "g": 0.36, "b": 0.43, "a": 1.0},
                        "metallic": 0.15,
                        "roughness": 0.5,
                        "emissive": {"r": 0, "g": 0, "b": 0, "a": 1},
                        "emissive_strength": 0
                    },
                    "visible": true
                },
                "scripts": scripts
            },
            {
                "name": "Witness",
                "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
            }
        ]
    })
}

fn build_app(with_script: bool) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_physics/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Script physics poses'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene(with_script).to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn position(app: &App, name: &str) -> Vec3 {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap();
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
}

#[test]
fn scripts_read_the_physics_pose_in_fixed_update_and_update() {
    let mut app = build_app(true);
    app.step_frames(30, DT);

    let crate_position = position(&app, "Crate");
    let witness = position(&app, "Witness");
    assert!(
        crate_position.y < 3.0,
        "a colour edit must not stop the fall"
    );
    assert_eq!(
        witness.x, crate_position.y,
        "onUpdate reads the just-completed physics step"
    );
    assert!(
        witness.y > crate_position.y && witness.y < 4.0,
        "onFixedUpdate reads the previous step"
    );
}

#[test]
fn colour_edits_keep_the_same_physics_trajectory() {
    let mut scripted = build_app(true);
    let mut control = build_app(false);
    scripted.step_frames(30, DT);
    control.step_frames(30, DT);
    assert_eq!(position(&scripted, "Crate"), position(&control, "Crate"));
}
