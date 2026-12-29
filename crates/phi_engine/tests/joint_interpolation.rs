//! A body on a joint moves smoothly between two fixed steps.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Quat, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_render::FrameDesc;
use phi_scene::{
    set_parent, world_transform_3d, Body, BodyKind, Collider3D, InterpolatedPose3D, Joint,
    KeepTransform, SCENE_VERSION,
};
use phi_script::ScriptSource;
use serde_json::json;

const FIXED_DT: f32 = 1.0 / 60.0;

/// A panel that swings down on a hinge below a kinematic base.
fn app() -> App {
    app_with_base(json!({ "kind": "kinematic" }))
}

fn app_with_base(base: serde_json::Value) -> App {
    let scene = json!({
        "version": SCENE_VERSION,
        "entities": [{
            "name": "Base",
            "transform3d": { "position": [0, 2, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
            "body": base,
            "collider3d": { "shape": { "sphere": { "radius": 0.05 } } },
            "children": [{
                "name": "Panel",
                "transform3d": {
                    "position": [0.5, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]
                },
                "body": { "kind": "dynamic" },
                "collider3d": { "shape": { "box": { "half_extents": [0.4, 0.05, 0.1] } } },
                "joint": { "kind": "hinge", "axis": [0, 0, 1], "anchor": [-0.5, 0, 0] },
                "mesh3d": {
                    "shape": "cube",
                    "material": {
                        "albedo": { "r": 0.8, "g": 0.8, "b": 0.8, "a": 1.0 },
                        "metallic": 0.0,
                        "roughness": 0.5,
                        "emissive": { "r": 0, "g": 0, "b": 0, "a": 1 },
                        "emissive_strength": 0
                    },
                    "visible": true
                }
            }]
        }]
    });
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_interpolation/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Joint interpolation'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(path),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn panel(app: &App) -> Transform3D {
    *app.world
        .get_component::<Transform3D>(id(app, "Panel"))
        .unwrap()
}

fn shown(app: &App) -> (Vec3, Quat) {
    let (_, rotation, position) = FrameDesc::extract(&app.world).meshes[0]
        .transform
        .to_scale_rotation_translation();
    (position, rotation)
}

#[test]
fn a_panel_on_a_hinge_shows_between_its_two_last_fixed_steps() {
    let mut app = app();
    for _ in 0..10 {
        app.tick(FIXED_DT);
    }
    let before = panel(&app);
    app.tick(FIXED_DT);
    let after = panel(&app);
    assert!(
        after.rotation.angle_between(before.rotation) > 0.01,
        "the panel does not swing: {before:?} {after:?}"
    );
    app.tick(FIXED_DT / 2.0);
    let (position, rotation) = shown(&app);
    let base = Vec3::new(0.0, 2.0, 0.0);
    let expected = base + before.position.lerp(after.position, 0.5);
    assert!(
        position.abs_diff_eq(expected, 1.0e-5),
        "the panel shows at {position}, and not between {} and {}",
        base + before.position,
        base + after.position
    );
    let half = before.rotation.slerp(after.rotation, 0.5);
    assert!(rotation.angle_between(half) < 1.0e-4, "{rotation} {half}");
}

fn id(app: &App, name: &str) -> Entity {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap();
    entity
}

fn world_position(app: &App, name: &str) -> Vec3 {
    let global = world_transform_3d(&app.world, id(app, name)).unwrap();
    Vec3::from(global.0.translation)
}

#[test]
fn a_panel_that_gets_another_parent_with_its_world_pose_shows_no_jump() {
    let mut app = app();
    for _ in 0..10 {
        app.tick(FIXED_DT);
    }
    let other = app.world.spawn();
    app.world.insert_component(other, Name("Other".to_owned()));
    app.world.insert_component(
        other,
        Transform3D {
            position: Vec3::new(-3.0, 1.0, 0.5),
            rotation: Quat::from_rotation_y(0.7),
            ..Transform3D::default()
        },
    );
    app.world.insert_component(
        other,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    app.world.insert_component(other, Collider3D::default());
    let panel = id(&app, "Panel");
    let before = world_position(&app, "Panel");
    set_parent(&mut app.world, panel, Some(other), KeepTransform::World).unwrap();
    app.tick(FIXED_DT / 2.0);
    let (position, _) = shown(&app);
    assert!(
        position.abs_diff_eq(before, 1.0e-4),
        "the panel shows at {position} after the new parent, and it was at {before}"
    );
    app.tick(FIXED_DT / 2.0);
    let first = world_position(&app, "Panel");
    app.tick(FIXED_DT);
    let second = world_position(&app, "Panel");
    app.tick(FIXED_DT / 2.0);
    let (position, _) = shown(&app);
    assert!(
        position.abs_diff_eq(first.lerp(second, 0.5), 1.0e-4),
        "the panel shows at {position}, and not between {first} and {second}"
    );
}

#[test]
fn a_joint_that_goes_and_comes_back_takes_the_pose_history_with_it() {
    let mut app = app();
    for _ in 0..10 {
        app.tick(FIXED_DT);
    }
    let panel = id(&app, "Panel");
    let has_history = |app: &App| {
        app.world
            .get_component::<InterpolatedPose3D>(panel)
            .is_some()
    };
    assert!(has_history(&app));
    app.world.get_component_mut::<Joint>(panel).unwrap().enabled = false;
    app.tick(FIXED_DT);
    assert!(
        !has_history(&app),
        "a free body with a parent kept its pose history"
    );
    app.tick(FIXED_DT / 2.0);
    let (position, _) = shown(&app);
    let now = world_position(&app, "Panel");
    assert!(position.abs_diff_eq(now, 1.0e-5), "{position} {now}");
    app.world.get_component_mut::<Joint>(panel).unwrap().enabled = true;
    app.tick(FIXED_DT / 2.0);
    let first = world_position(&app, "Panel");
    app.tick(FIXED_DT);
    let second = world_position(&app, "Panel");
    assert!(has_history(&app));
    app.tick(FIXED_DT / 2.0);
    let (position, _) = shown(&app);
    assert!(
        position.abs_diff_eq(first.lerp(second, 0.5), 1.0e-4),
        "the panel shows at {position}, and not between {first} and {second}"
    );
}

fn base_position(app: &App) -> Vec3 {
    app.world
        .get_component::<Transform3D>(id(app, "Base"))
        .unwrap()
        .position
}

/// The base falls with its panel, so the picture blends the base first and puts the blend of the
/// local pose of the panel on top.
#[test]
fn a_panel_on_a_falling_base_shows_between_its_two_last_fixed_steps() {
    let mut app = app_with_base(json!({ "kind": "dynamic", "lock_rotation": true }));
    for _ in 0..10 {
        app.tick(FIXED_DT);
    }
    let (base_before, before) = (base_position(&app), panel(&app));
    app.tick(FIXED_DT);
    let (base_after, after) = (base_position(&app), panel(&app));
    assert!(
        base_after.y < base_before.y - 1.0e-3,
        "the base does not fall"
    );
    app.tick(FIXED_DT / 2.0);
    let (position, _) = shown(&app);
    let expected = base_before.lerp(base_after, 0.5) + before.position.lerp(after.position, 0.5);
    assert!(
        position.abs_diff_eq(expected, 1.0e-4),
        "the panel shows at {position}, and not at {expected}"
    );
}
