//! A script teleports a body below a parent with `resetPhysicsInterpolation()`, in 2D and 3D.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Tag, Vec3};
use phi_engine::LoadedProject;
use phi_scene::{
    apply_scene_command, world_transform_2d, world_transform_3d, PhysicsTeleport2D,
    PhysicsTeleport3D, SceneCommand,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;
const DIMENSIONS: [&str; 2] = ["2d", "3d"];

/// A box of one unit with the fields of `other`.
fn boxed(dimension: &str, name: &str, x: f32, y: f32, other: Value) -> Value {
    let transform = match dimension {
        "2d" => json!({ "position": [x, y], "rotation": 0, "scale": [1, 1], "z": 0 }),
        _ => json!({ "position": [x, y, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] }),
    };
    let mut entity = json!({ "name": name });
    entity[format!("transform{dimension}")] = transform;
    entity[format!("collider{dimension}")] = match dimension {
        "2d" => json!({ "shape": { "rectangle": { "half_extents": [0.5, 0.5] } } }),
        _ => json!({ "shape": { "box": { "half_extents": [0.5, 0.5, 0.5] } } }),
    };
    let fields = entity.as_object_mut().unwrap();
    fields.extend(other.as_object().unwrap().clone());
    entity
}

/// `entities` without gravity, and a director with the script.
fn game(component: &str, props: Value, mut entities: Vec<Value>) -> App {
    entities.push(json!({
        "name": "Director",
        "scripts": [{ "component": component, "props": props }]
    }));
    let scene = json!({ "version": 24, "entities": entities });
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_teleport/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Script teleport'\n[physics]\ngravity = [0.0, 0.0, 0.0]\n\
         gravity_2d = [0.0, 0.0]\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn find(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    let found = names.iter().find(|(_, candidate)| candidate.0 == name);
    found.unwrap_or_else(|| panic!("no entity {name}")).0
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(ToString::to_string)
}

fn world_place(app: &App, dimension: &str, name: &str) -> Vec3 {
    let entity = find(app, name);
    if dimension == "2d" {
        let world = world_transform_2d(&app.world, entity).unwrap();
        world.affine.translation.extend(0.0)
    } else {
        let world = world_transform_3d(&app.world, entity).unwrap();
        world.0.translation.into()
    }
}

/// The places of the hero and of the crate, 0.5 seconds after the hero moved 40 units.
fn places_after_the_move(dimension: &str, resets: bool) -> [Vec3; 2] {
    // The parent is above the two boxes, so it touches nothing.
    let mut parent = boxed(
        dimension,
        "Parent",
        0.0,
        9.0,
        json!({ "body": { "kind": "kinematic" } }),
    );
    let hero = boxed(
        dimension,
        "Hero",
        0.0,
        -9.0,
        json!({ "character_body": {} }),
    );
    parent["children"] = json!([hero]);
    let load = boxed(
        dimension,
        "Crate",
        1.0,
        0.0,
        json!({ "body": { "kind": "dynamic" } }),
    );
    let mut app = game(
        "TeleportNextToCrate",
        json!({ "resets": resets }),
        vec![parent, load],
    );
    app.step_frames(33, DT);
    assert_eq!(script_error(&app), None);
    ["Hero", "Crate"].map(|name| world_place(&app, dimension, name))
}

#[test]
fn a_reset_character_leaves_the_crate_that_it_touches_in_place() {
    for dimension in DIMENSIONS {
        let [hero, load] = places_after_the_move(dimension, true);
        assert!(hero.distance(Vec3::X * 40.0) < 0.01, "{dimension}: {hero}");
        assert!(load.distance(Vec3::X) < 0.01, "{dimension}: {load}");
    }
}

/// This shows that the crate of the test above touches the character.
#[test]
fn without_a_reset_the_crate_gets_the_speed_of_the_jump() {
    for dimension in DIMENSIONS {
        let [hero, load] = places_after_the_move(dimension, false);
        assert!(hero.distance(Vec3::X * 40.0) < 0.01, "{dimension}: {hero}");
        assert!(load.x > 30.0, "{dimension}: {load}");
    }
}

#[test]
fn a_character_teleports_with_its_platform_and_stands_on_it() {
    for dimension in DIMENSIONS {
        for hero_first in [false, true] {
            let mut platform = boxed(
                dimension,
                "Parent",
                0.0,
                0.0,
                json!({ "body": { "kind": "kinematic" } }),
            );
            let hero = boxed(
                dimension,
                "Hero",
                0.0,
                1.01,
                json!({ "character_body": {} }),
            );
            platform["children"] = json!([hero]);
            let props = json!({ "heroFirst": hero_first });
            let mut app = game("PlatformTeleport", props, vec![platform]);
            app.step_frames(10, DT);
            assert_eq!(script_error(&app), None, "{dimension}");
            let expected = Vec3::new(40.0, 8.01, 0.0);
            let hero = world_place(&app, dimension, "Hero");
            assert!(hero.distance(expected) < 0.001, "{dimension}: {hero}");
        }
    }
}

/// If the next physics step takes the place of the entity as a teleport.
fn teleports(app: &App, dimension: &str, entity: Entity) -> bool {
    if dimension == "2d" {
        let mark = app.world.get_component::<PhysicsTeleport2D>(entity);
        mark.is_some()
    } else {
        let mark = app.world.get_component::<PhysicsTeleport3D>(entity);
        mark.is_some()
    }
}

/// The bodies of an error text of a script or a command.
fn named_bodies(error: &str) -> &str {
    let (_, bodies) = error.split_once(" needs ").unwrap();
    let end = bodies.find(" to reset physics").or(bodies.find(". It got"));
    &bodies[..end.unwrap()]
}

#[test]
fn a_script_and_a_command_accept_and_refuse_the_same_children() {
    let fixed = |enabled: bool| json!({ "kind": "fixed", "enabled": enabled });
    let children = [
        ("Character", json!({ "character_body": {} }), true),
        (
            "Joined",
            json!({ "body": { "kind": "dynamic" }, "joint": fixed(true) }),
            true,
        ),
        (
            "Broken",
            json!({ "body": { "kind": "dynamic" }, "joint": fixed(false) }),
            false,
        ),
        ("Loose", json!({ "body": { "kind": "dynamic" } }), false),
        ("Carried", json!({ "body": { "kind": "kinematic" } }), false),
        ("Still", json!({ "body": {} }), false),
        ("Shape", json!({}), false),
    ];
    for dimension in DIMENSIONS {
        let mut parent = boxed(
            dimension,
            "Parent",
            0.0,
            0.0,
            json!({ "body": { "kind": "kinematic" } }),
        );
        let list = children.iter().zip(1..);
        parent["children"] = list
            .map(|((name, fields, _), x)| {
                boxed(dimension, name, x as f32 * 5.0, 0.0, fields.clone())
            })
            .collect();
        let mut app = game("TeleportCheck", json!({}), vec![parent]);
        // The frame is shorter than a fixed step, so no physics step takes the marks away.
        app.step_frames(1, DT / 4.0);
        assert_eq!(script_error(&app), None, "{dimension}");
        for (name, _, accepted) in &children {
            let entity = find(&app, name);
            let id = entity.to_u64();
            let result = find(&app, &format!("Result of {name}"));
            let script = app.world.get_component::<Tag>(result).unwrap().0.clone();
            assert_eq!(teleports(&app, dimension, entity), *accepted, "{name}");
            let command = apply_scene_command(
                &mut app.world,
                SceneCommand::ResetPhysicsInterpolation { id },
            );
            let case = format!("{name} in {dimension}: {script}");
            assert_eq!(command.is_ok(), *accepted, "{case}");
            match command {
                Ok(_) => assert_eq!(script, "reset", "{case}"),
                Err(error) => assert_eq!(
                    named_bodies(&script),
                    named_bodies(&error.to_string()),
                    "{case}"
                ),
            }
        }
    }
}
