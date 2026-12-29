//! A 2D body on a joint moves smoothly between two fixed steps.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform2D, Vec2};
use phi_engine::LoadedProject;
use phi_render::FrameDesc;
use phi_scene::SCENE_VERSION;
use phi_script::ScriptSource;
use serde_json::{json, Value};

const FIXED_DT: f32 = 1.0 / 60.0;
const BASE: Vec2 = Vec2::new(0.0, 2.0);

fn at(position: Vec2) -> Value {
    json!({ "position": position, "rotation": 0, "scale": [1, 1], "z": 0 })
}

/// A panel that swings down on a hinge below a kinematic base.
fn app() -> App {
    let scene = json!({ "version": SCENE_VERSION, "entities": [{
        "name": "Base",
        "transform2d": at(BASE),
        "body": { "kind": "kinematic" },
        "collider2d": { "shape": { "circle": { "radius": 0.05 } } },
        "children": [{
            "name": "Panel",
            "transform2d": at(Vec2::X * 0.5),
            "body": { "kind": "dynamic" },
            "collider2d": { "shape": { "rectangle": { "half_extents": [0.4, 0.05] } } },
            "joint": { "kind": "hinge", "anchor": [-0.5, 0] },
            "sprite2d": {
                "color": { "r": 1, "g": 1, "b": 1, "a": 1 },
                "emissive": 0,
                "shape": "quad",
                "visible": true
            }
        }]
    }] });
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_interpolation_2d/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Joint interpolation 2D'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(path),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn panel(app: &App) -> Transform2D {
    let names = app.world.query::<Name>();
    let (entity, _) = names.iter().find(|(_, name)| name.0 == "Panel").unwrap();
    *app.world.get_component(*entity).unwrap()
}

#[test]
fn a_2d_panel_on_a_hinge_shows_between_its_two_last_fixed_steps() {
    let mut app = app();
    for _ in 0..10 {
        app.tick(FIXED_DT);
    }
    let before = panel(&app);
    app.tick(FIXED_DT);
    let after = panel(&app);
    assert!(
        (after.rotation - before.rotation).abs() > 0.01,
        "the panel does not swing: {before:?} {after:?}"
    );
    app.tick(FIXED_DT / 2.0);
    let shown = FrameDesc::extract(&app.world).sprites[0].transform;
    let position = BASE + before.position.lerp(after.position, 0.5);
    let rotation = (before.rotation + after.rotation) / 2.0;
    assert!(
        shown.position.abs_diff_eq(position, 1.0e-5) && (shown.rotation - rotation).abs() < 1.0e-4,
        "the panel shows at {shown:?}, and not between {before:?} and {after:?}"
    );
}
