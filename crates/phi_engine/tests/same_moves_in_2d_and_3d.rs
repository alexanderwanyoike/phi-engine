//! Tests that the picture shows a move of a 2D body in the same way as a move of a 3D body.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::App;
use phi_engine::LoadedProject;
use phi_render::FrameDesc;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const WHITE: [(&str, f32); 4] = [("r", 1.0), ("g", 1.0), ("b", 1.0), ("a", 1.0)];

fn flat_transform(y: f32) -> Value {
    json!({ "position": [0, y], "rotation": 0, "scale": [1, 1], "z": 0 })
}

fn deep_transform(y: f32) -> Value {
    json!({ "position": [0, y, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

/// A 2D body and a 3D body at the same height, with one script that moves both.
fn build_app(script: &str, kind: &str) -> App {
    let color = BTreeMap::from(WHITE);
    let entities = json!([
        {
            "name": "Flat",
            "transform2d": flat_transform(4.0),
            "body": { "kind": kind },
            "collider2d": {},
            "sprite2d": { "color": color, "emissive": 0, "shape": "quad", "visible": true }
        },
        {
            "name": "Deep",
            "transform3d": deep_transform(4.0),
            "body": { "kind": kind },
            "collider3d": {},
            "mesh3d": {
                "shape": "cube",
                "material": {
                    "albedo": color,
                    "metallic": 0,
                    "roughness": 1,
                    "emissive": color,
                    "emissive_strength": 0
                },
                "visible": true
            }
        },
        {
            "name": "Stand",
            "transform2d": flat_transform(2.0),
            "transform3d": deep_transform(2.0),
            "scripts": [{ "component": script, "props": {} }]
        }
    ]);
    let scene = json!({ "version": 7, "entities": entities }).to_string();
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/same_moves/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Same moves'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene)]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

/// The height of the sprite and of the mesh in the picture.
fn shown_heights(app: &App) -> (f32, f32) {
    let frame = FrameDesc::extract(&app.world);
    (
        frame.sprites[0].transform.position.y,
        frame.meshes[0].transform.w_axis.y,
    )
}

#[test]
fn the_picture_of_a_2d_body_follows_each_move_as_in_3d() {
    for script in ["FrameMove", "FixedMove", "WorldMove", "NewParent"] {
        for kind in ["kinematic", "dynamic"] {
            let mut app = build_app(script, kind);
            let mut highest = 0.0_f32;
            // A display with 144 frames each second also shows places between the fixed steps.
            for frame in 0..40 {
                app.tick(1.0 / 144.0);
                let (flat, deep) = shown_heights(&app);
                assert!(
                    (flat - deep).abs() < 1e-4,
                    "{script}, {kind}, frame {frame}: 2D at {flat}, 3D at {deep}"
                );
                highest = highest.max(flat);
            }
            let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
            assert_eq!(runtime.first_error(), None);
            assert!(highest > 5.5, "{script}, {kind}: the script moved the body");
        }
    }
}
