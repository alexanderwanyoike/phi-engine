//! An exported scene keeps each joint and the zero of its limits.

use phi_core::{Quat, Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, set_parent, Body, BodyKind,
    KeepTransform, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

fn load(entities: &Value) -> (World, Vec<phi_core::Entity>) {
    let scene = json!({ "version": 24, "entities": entities });
    let scene: SceneDocument = serde_json::from_value(scene).unwrap();
    let mut world = World::new();
    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    (world, entities)
}

fn exported(world: &World) -> Value {
    serde_json::to_value(export_scene(world).unwrap()).unwrap()["entities"].clone()
}

fn transform_3d(position: [f32; 3], scale: [f32; 3]) -> Value {
    json!({ "position": position, "rotation": [0.0, 0.0, 0.0, 1.0], "scale": scale })
}

/// A frame, a group with a scale, and a door on a hinge.
fn doorway() -> Value {
    json!([{
        "transform3d": transform_3d([5.0, 0.0, 0.0], [2.0, 2.0, 2.0]),
        "body": {},
        "children": [{
            "transform3d": transform_3d([0.0, 1.0, 0.0], [1.0, 3.0, 1.0]),
            "children": [{
                "transform3d": transform_3d([0.5, 0.0, 0.0], [1.0, 1.0, 1.0]),
                "body": { "kind": "dynamic" },
                "joint": {
                    "kind": "hinge",
                    "anchor": [-0.5, 0.0, 0.0],
                    "axis": [0.0, 1.0, 0.0],
                    "limits_degrees": [0.0, 90.0]
                }
            }]
        }]
    }])
}

fn joint_of_the_door(entities: &Value) -> &Value {
    &entities[0]["children"][0]["children"][0]["joint"]
}

#[test]
fn an_export_gives_the_fields_of_the_file_again() {
    let file = doorway();
    let (world, _) = load(&file);
    assert_eq!(
        joint_of_the_door(&exported(&world)),
        joint_of_the_door(&file)
    );
}

#[test]
fn an_export_leaves_out_the_default_values() {
    let mut file = doorway();
    let joint = &mut file[0]["children"][0]["children"][0]["joint"];
    *joint = json!({
        "kind": "ball",
        "enabled": true,
        "anchor": [0.0, 0.0, 0.0],
        "axis": [0.0, 1.0, 0.0]
    });
    let (world, _) = load(&file);
    assert_eq!(
        joint_of_the_door(&exported(&world)),
        &json!({ "kind": "ball" })
    );
}

/// Without the rest pose, a door that loads half open would have the zero of its limits there.
#[test]
fn a_door_that_is_half_open_keeps_its_rest_pose() {
    let (mut world, entities) = load(&doorway());
    let door = world.get_component_mut::<Transform3D>(entities[2]).unwrap();
    door.rotation = Quat::from_rotation_y(0.7);
    let half_open = exported(&world);
    let rest = joint_of_the_door(&half_open)["rest"].clone();
    // The place of the door in the space of the frame. The group is 1 unit up.
    assert_eq!(rest["position"], json!([0.5, 1.0, 0.0]));
    assert_eq!(rest["rotation"], json!([0.0, 0.0, 0.0, 1.0]));

    let (mut again, entities) = load(&half_open);
    assert_eq!(exported(&again), half_open);
    let door = again.get_component_mut::<Transform3D>(entities[2]).unwrap();
    door.rotation = Quat::IDENTITY;
    assert_eq!(
        joint_of_the_door(&exported(&again)),
        joint_of_the_door(&doorway())
    );
}

#[test]
fn a_motion_of_the_body_above_does_not_change_the_rest_pose() {
    let (mut world, entities) = load(&doorway());
    let frame = world.get_component_mut::<Transform3D>(entities[0]).unwrap();
    frame.position = Vec3::new(-3.0, 2.0, 1.0);
    frame.rotation = Quat::from_rotation_x(1.1);
    assert_eq!(joint_of_the_door(&exported(&world)).get("rest"), None);
}

#[test]
fn a_2d_arm_that_swings_keeps_its_rest_pose() {
    let transform =
        |x: f32| json!({ "position": [x, 0.25], "rotation": 0.5, "scale": [1.0, 1.0], "z": 0.0 });
    let joint = json!({ "kind": "hinge", "anchor": [0.0, 0.5], "limits_degrees": [-150.0, 60.0] });
    let file = json!([{
        "transform2d": transform(1.0),
        "body": {},
        "children": [{ "transform2d": transform(2.0), "body": {}, "joint": joint }]
    }]);
    let (mut world, entities) = load(&file);
    assert_eq!(exported(&world)[0]["children"][0]["joint"], joint);

    let arm = world.get_component_mut::<Transform2D>(entities[1]).unwrap();
    arm.rotation = -1.0;
    let swung = exported(&world);
    let expected = json!({ "position": [2.0, 0.25], "rotation": 0.5 });
    assert_eq!(swung[0]["children"][0]["joint"]["rest"], expected);
    assert_eq!(exported(&load(&swung).0), swung);
}

#[test]
fn a_command_cannot_take_a_body_from_a_joint() {
    let (mut world, entities) = load(&doorway());
    let before = exported(&world);
    let door = entities[2].to_u64();
    for (id, reason) in [
        (door, "a joint needs a body on the same entity"),
        (
            entities[0].to_u64(),
            "a joint needs a body on an entity above it",
        ),
    ] {
        let error = apply_scene_command(&mut world, SceneCommand::SetBody { id, body: None });
        assert_eq!(
            error.unwrap_err().to_string(),
            format!("entity {door}.joint: {reason}")
        );
    }
    assert_eq!(exported(&world), before);
}

/// A game can take the body above away. The joint then does nothing, and the door stays editable.
#[test]
fn a_door_without_its_frame_still_accepts_commands() {
    let (mut world, entities) = load(&doorway());
    set_parent(&mut world, entities[2], None, KeepTransform::World).unwrap();
    let body = Some(Body {
        kind: BodyKind::Kinematic,
        ..Body::default()
    });
    let id = entities[2].to_u64();
    apply_scene_command(&mut world, SceneCommand::SetBody { id, body }).unwrap();
    assert_eq!(exported(&world)[1]["body"]["kind"], "kinematic");
}
