//! An export gives the error of the loader in place of a file that the loader refuses.

use phi_core::{Entity, Name, World};
use phi_scene::{
    export_scene, load_scene_into_world, set_parent, KeepTransform, SceneDocument, SCENE_VERSION,
};
use serde_json::{json, Value};

fn load(entities: &Value) -> World {
    let scene = json!({ "version": SCENE_VERSION, "entities": entities });
    let scene: SceneDocument = serde_json::from_value(scene).unwrap();
    let mut world = World::new();
    load_scene_into_world(&mut world, &scene).unwrap();
    world
}

fn id(world: &World, name: &str) -> Entity {
    world
        .query::<Name>()
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn at(position: [f32; 3]) -> Value {
    json!({ "position": position, "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

/// A script makes the door a root, so its joint has no body above it.
#[test]
fn an_export_of_a_joint_without_a_body_above_it_names_the_entity() {
    let mut world = load(&json!([{
        "name": "Frame",
        "transform3d": at([0.0; 3]),
        "body": {},
        "children": [{
            "name": "Door",
            "transform3d": at([0.5, 0.0, 0.0]),
            "body": { "kind": "dynamic" },
            "joint": { "kind": "hinge", "anchor": [-0.5, 0, 0], "axis": [0, 1, 0] }
        }]
    }]));
    let door = id(&world, "Door");
    set_parent(&mut world, door, None, KeepTransform::World).unwrap();
    assert_eq!(
        export_scene(&world).unwrap_err().to_string(),
        format!(
            "entity {} \"Door\".joint: a joint needs a body on an entity above it",
            door.to_u64()
        )
    );
}

/// A script makes a 2D flap a root, so its joint has no body above it.
#[test]
fn an_export_of_a_2d_joint_without_a_body_above_it_names_the_entity() {
    let at_2d = |x: f32| json!({ "position": [x, 0], "rotation": 0, "scale": [1, 1], "z": 0 });
    let mut world = load(&json!([{
        "name": "Hatch",
        "transform2d": at_2d(0.0),
        "body": {},
        "children": [{
            "name": "Flap",
            "transform2d": at_2d(0.5),
            "body": { "kind": "dynamic" },
            "joint": { "kind": "hinge", "anchor": [-0.5, 0] }
        }]
    }]));
    let flap = id(&world, "Flap");
    set_parent(&mut world, flap, None, KeepTransform::World).unwrap();
    assert_eq!(
        export_scene(&world).unwrap_err().to_string(),
        format!(
            "entity {} \"Flap\".joint: a joint needs a body on an entity above it",
            flap.to_u64()
        )
    );
}

/// A script moves a 3D hit box below a 2D body. The body has a 3D transform too, so the hit box
/// wants to join it.
#[test]
fn an_export_of_a_collider_below_a_body_of_the_other_dimension_names_the_entity() {
    let mut world = load(&json!([
        {
            "name": "Paddle",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "transform3d": at([0.0; 3]),
            "body": { "kind": "kinematic" },
            "collider2d": {}
        },
        {
            "name": "Crate",
            "transform3d": at([0.0; 3]),
            "body": { "kind": "dynamic" },
            "children": [{
                "name": "Hit box",
                "transform3d": at([0.0; 3]),
                "collider3d": {}
            }]
        }
    ]));
    let (paddle, hit_box) = (id(&world, "Paddle"), id(&world, "Hit box"));
    set_parent(&mut world, hit_box, Some(paddle), KeepTransform::Local).unwrap();
    let error = export_scene(&world).unwrap_err().to_string();
    assert!(
        error.starts_with(&format!(
            "entity {} \"Hit box\".collider3d: the 3D collider of \"Hit box\" cannot join the 2D \
             body \"Paddle\" (entity {})",
            hit_box.to_u64(),
            paddle.to_u64()
        )),
        "{error}"
    );
}
