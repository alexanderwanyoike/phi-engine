//! A script reads, changes and spawns joints in 2D and 3D.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Transform3D, Vec3, World};
use phi_engine::LoadedProject;
use phi_scene::{
    apply_scene_command, export_scene, joint_fields, load_scene_into_world, JointKindName,
    SceneCommand,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

fn transform(dimension: &str, x: f32, y: f32) -> Value {
    match dimension {
        "2d" => json!({ "position": [x, y], "rotation": 0, "scale": [1, 1], "z": 0 }),
        _ => json!({ "position": [x, y, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] }),
    }
}

/// The root gets its transform from the placement.
fn prefab(joint: Value) -> String {
    json!({ "version": 24, "root": { "name": "Placed", "body": {}, "joint": joint } }).to_string()
}

/// A frame with one closed part for each joint, and a director with the script.
fn game(component: &str, dimension: &str, joints: Value) -> App {
    let field = format!("transform{dimension}");
    let joints = joints.as_object().unwrap().iter();
    let parts: Vec<_> = joints
        .map(|(name, joint)| {
            json!({
                "name": name, (field.as_str()): transform(dimension, 0.5, 0.0),
                "body": {}, "joint": joint
            })
        })
        .collect();
    let scene = json!({ "version": 24, "entities": [
        { "name": "Frame", (field.as_str()): transform(dimension, 0.0, 0.0), "body": {}, "children": parts },
        {
            "name": "Director", "transform3d": transform("3d", 0.0, 0.0),
            "scripts": [{ "component": component, "props": {} }]
        }
    ] });
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_joints/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Script joints'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::from([
            (
                "prefabs/hinge.pfb".to_owned(),
                prefab(json!({ "kind": "hinge", "limits_degrees": [-80, 10] })),
            ),
            (
                "prefabs/fixed.pfb".to_owned(),
                prefab(json!({ "kind": "fixed" })),
            ),
        ]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn find(app: &App, name: &str) -> Option<Entity> {
    let names = app.world.query::<Name>().into_iter();
    let mut found = names.filter(|(_, candidate)| candidate.0 == name);
    found.next().map(|(entity, _)| entity)
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(ToString::to_string)
}

fn assert_the_export_loads(app: &App) {
    let scene = export_scene(&app.world).unwrap();
    load_scene_into_world(&mut World::new(), &scene).unwrap();
}

/// The place of the panel below the drone, and its angle in degrees.
fn panel(app: &App, dimension: &str) -> (Vec3, f32) {
    let panel = find(app, "Panel").unwrap();
    if dimension == "2d" {
        let transform = app.world.get_component::<Transform2D>(panel).unwrap();
        (
            transform.position.extend(0.0),
            transform.rotation.to_degrees(),
        )
    } else {
        let transform = app.world.get_component::<Transform3D>(panel).unwrap();
        let turn = transform.rotation;
        (
            transform.position,
            (2.0 * turn.z.atan2(turn.w)).to_degrees(),
        )
    }
}

#[test]
fn a_spawned_panel_hangs_swings_in_its_limits_and_falls_when_its_joint_breaks() {
    for (dimension, component) in [("3d", "PanelDrone"), ("2d", "FlatPanelDrone")] {
        let mut app = game(component, dimension, json!({}));
        app.step_frames(1, DT);
        assert_eq!(script_error(&app), None, "{dimension}");
        for _ in 0..200 {
            app.step_frames(1, DT);
            let (_, angle) = panel(&app, dimension);
            assert!((-62.0..=12.0).contains(&angle), "{dimension}: {angle}");
        }
        let (place, angle) = panel(&app, dimension);
        assert!((angle + 60.0).abs() < 2.0, "{dimension}: {angle}");
        let edge = Vec3::new(0.25, -0.433, 0.0);
        assert!(place.distance(edge) < 0.02, "{dimension}: {place}");
        assert_the_export_loads(&app);

        app.step_frames(120, DT);
        let (place, _) = panel(&app, dimension);
        assert!(place.y < -3.0, "{dimension}: {place}");
        assert_the_export_loads(&app);
        assert_eq!(script_error(&app), None, "{dimension}");
    }
}

#[test]
fn a_script_reads_each_3d_joint_and_each_wrong_value_changes_nothing() {
    let joints = json!({
        "Hinge": {
            "kind": "hinge", "enabled": false, "anchor": [-0.5, 0, 0], "axis": [0, 0, 1],
            "limits_degrees": [-80, 10]
        },
        "Ball": { "kind": "ball", "swing_degrees": 40, "twist_degrees": [-20, 20] },
        "Slider": { "kind": "slider", "axis": [1, 0, 0], "limits": [0, 1.5] },
        "Fixed": { "kind": "fixed" }
    });
    let mut app = game("JointRules", "3d", joints);
    app.step_frames(2, DT);
    assert_eq!(script_error(&app), None);
    assert!(find(&app, "Done").is_some());
}

#[test]
fn a_script_reads_a_2d_joint_and_each_wrong_value_changes_nothing() {
    let hinge = json!({ "kind": "hinge", "anchor": [-0.5, 0], "limits_degrees": [-80, 10] });
    let mut app = game("FlatJointRules", "2d", json!({ "Hinge": hinge }));
    app.step_frames(2, DT);
    assert_eq!(script_error(&app), None);
    assert!(find(&app, "Done").is_some());
}

#[test]
fn a_prefab_root_gets_the_joint_class_of_its_placement() {
    let mut app = game("PrefabPanels", "2d", json!({}));
    app.step_frames(10, DT);
    assert_eq!(script_error(&app), None);
    assert!(find(&app, "Done").is_some());
    let joint = joint_fields(&app.world, find(&app, "Placed").unwrap()).unwrap();
    assert!(!joint.enabled, "the change of the script reached the world");
}

#[test]
fn a_script_follows_the_joint_of_an_agent() {
    let hinge =
        |upper: f32| json!({ "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [0, upper] });
    let mut app = game("JointWatcher", "3d", json!({ "Hinge": hinge(90.0) }));
    let seen = |app: &mut App, joint: Option<Value>| {
        if let Some(joint) = joint {
            let id = find(app, "Hinge").unwrap().to_u64();
            let joint = serde_json::from_value(joint).unwrap();
            apply_scene_command(&mut app.world, SceneCommand::SetJoint { id, joint }).unwrap();
        }
        app.step_frames(2, DT);
        assert_eq!(script_error(app), None);
        let director = find(app, "Director").unwrap();
        let place = app.world.get_component::<Transform3D>(director).unwrap();
        place.position.to_array()
    };
    assert_eq!(seen(&mut app, None), [90.0, 1.0, 1.0]);
    assert_eq!(seen(&mut app, Some(hinge(45.0))), [45.0, 1.0, 1.0]);
    // The object that the script holds also gets the new kind.
    assert_eq!(
        seen(&mut app, Some(json!({ "kind": "ball" }))),
        [-1.0, 2.0, 1.0]
    );
    assert_eq!(seen(&mut app, Some(hinge(50.0))), [50.0, 1.0, 1.0]);
    // The change of the script keeps the values of the agent.
    let joint = joint_fields(&app.world, find(&app, "Hinge").unwrap()).unwrap();
    assert!(!joint.enabled);
    assert_eq!(joint.kind, JointKindName::Hinge);
    assert_eq!(joint.limits_degrees, Some(vec![0.0, 50.0]));

    assert_eq!(seen(&mut app, Some(Value::Null)), [-1.0, -1.0, 0.0]);
    assert_eq!(seen(&mut app, Some(hinge(30.0))), [30.0, 1.0, 0.0]);
}

#[test]
fn the_joint_class_follows_the_dimension_of_the_body() {
    let mut app = game(
        "JointClassReporter",
        "3d",
        json!({ "Part": { "kind": "fixed" } }),
    );
    let classes = |app: &mut App| {
        app.step_frames(2, DT);
        assert_eq!(script_error(app), None);
        let director = find(app, "Director").unwrap();
        let place = app.world.get_component::<Transform3D>(director).unwrap();
        (place.position.x, place.position.y)
    };
    assert_eq!(classes(&mut app), (0.0, 1.0));
    for name in ["Frame", "Part"] {
        let entity = find(&app, name).unwrap();
        app.world.remove_component::<Transform3D>(entity);
        app.world.insert_component(entity, Transform2D::default());
    }
    assert_eq!(classes(&mut app), (1.0, 0.0));
}

#[test]
fn a_spawned_joint_with_no_body_above_it_is_an_error_and_makes_no_entity() {
    let mut app = game("LooseJoint", "3d", json!({}));
    app.step_frames(2, DT);
    let error = script_error(&app).unwrap();
    assert!(
        error.contains("joint: a joint needs a body on an entity above it"),
        "{error}"
    );
    assert_eq!(find(&app, "Loose"), None);
}
