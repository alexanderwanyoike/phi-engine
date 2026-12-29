//! An exported scene keeps each joint and the zero of its limits.

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Quat, Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, set_parent, Body, BodyKind, Image,
    ImageLoader, KeepTransform, SceneCommand, SceneDocument, Sprite2D, TextureLink,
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

/// The physics turns each body with the rotations of its chain, so a scale does not bend the angle.
#[test]
fn the_rest_angle_below_a_scaled_group_is_the_angle_of_the_body() {
    for scale in [[1.0, 3.0, 1.0], [0.0, 0.0, 0.0]] {
        let mut file = doorway();
        let tilt = Quat::from_rotation_z(0.4);
        let group = &mut file[0]["children"][0];
        group["transform3d"]["scale"] = json!(scale);
        group["children"][0]["transform3d"]["rotation"] = json!(tilt);
        let (mut world, entities) = load(&file);
        let door = world.get_component_mut::<Transform3D>(entities[2]).unwrap();
        door.rotation = Quat::IDENTITY;
        let half_open = exported(&world);
        let joint = joint_of_the_door(&half_open);
        assert_eq!(joint["rest"]["rotation"], json!(tilt), "{scale:?}");
    }
}

#[test]
fn the_2d_rest_angle_below_a_group_follows_a_mirror_and_does_not_wrap() {
    for (scale, angle) in [([1.0, 3.0], 3.5), ([-1.0, 1.0], -1.5)] {
        let transform = |rotation: f32, scale: [f32; 2]| json!({ "position": [0.0, 0.0], "rotation": rotation, "scale": scale, "z": 0.0 });
        let file = json!([{
            "transform2d": transform(0.0, [1.0, 1.0]),
            "body": {},
            "children": [{
                "transform2d": transform(1.0, scale),
                "children": [{
                    "transform2d": transform(2.5, [1.0, 1.0]),
                    "body": {},
                    "joint": { "kind": "hinge" }
                }]
            }]
        }]);
        let (mut world, entities) = load(&file);
        let arm = world.get_component_mut::<Transform2D>(entities[2]).unwrap();
        arm.rotation = 0.0;
        let turned = exported(&world);
        let joint = joint_of_the_door(&turned);
        assert_eq!(joint["rest"]["rotation"], json!(angle), "{scale:?}");
    }
}

/// The rest pose is in the space of the other body, so it has no meaning below a new one.
#[test]
fn a_joint_with_a_new_body_above_it_drops_its_old_rest_pose() {
    let (mut world, entities) = load(&doorway());
    let id = entities[1].to_u64();
    let body = Some(Body::default());
    apply_scene_command(&mut world, SceneCommand::SetBody { id, body }).unwrap();
    assert_eq!(joint_of_the_door(&exported(&world)).get("rest"), None);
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
    assert_eq!(
        world.get_component::<Body>(entities[2]).unwrap().kind,
        BodyKind::Kinematic
    );
}

/// Rust code can make a sprite with an image that no file names. Such an entity has no file form.
#[test]
fn a_body_command_does_not_need_a_file_form_of_the_entities_near_it() {
    let (mut world, entities) = load(&doorway());
    let mut server = AssetServer::new(MemoryReader::default());
    server.add_loader(ImageLoader);
    let image = server.load::<Image>("assets/other.png").unwrap();
    let sprite = Sprite2D {
        image: Some(TextureLink::Image(image)),
        ..Sprite2D::default()
    };
    world.insert_component(entities[1], sprite);
    let id = entities[0].to_u64();
    let error = apply_scene_command(&mut world, SceneCommand::SetBody { id, body: None });
    let door = entities[2].to_u64();
    assert_eq!(
        error.unwrap_err().to_string(),
        format!("entity {door}.joint: a joint needs a body on an entity above it")
    );
}
