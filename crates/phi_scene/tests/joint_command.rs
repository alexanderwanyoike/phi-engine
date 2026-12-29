//! A command adds, changes and removes a joint with the checks of the scene loader.

use phi_core::{Entity, Quat, Transform3D, World};
use phi_scene::{
    apply_scene_command, export_scene, joint_fields, load_scene_into_world, set_parent, Body,
    Collider2D, Collider3D, Joint, JointRest, KeepTransform, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

/// A frame with a body, and a door below it with a body and no joint.
struct Doorway {
    world: World,
    frame: Entity,
    door: Entity,
}

impl Doorway {
    fn new(dimension: &str) -> Self {
        let transform = |x: f32| match dimension {
            "2d" => json!({ "position": [x, 0], "rotation": 0, "scale": [1, 1], "z": 0 }),
            _ => json!({ "position": [x, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] }),
        };
        let field = format!("transform{dimension}");
        let file = json!({ "version": 24, "entities": [{
            (field.as_str()): transform(5.0),
            "body": {},
            "children": [{ (field.as_str()): transform(0.5), "body": { "kind": "dynamic" } }]
        }] });
        let file: SceneDocument = serde_json::from_value(file).unwrap();
        let mut world = World::new();
        let entities = load_scene_into_world(&mut world, &file).unwrap();
        Self {
            world,
            frame: entities[0],
            door: entities[1],
        }
    }

    fn try_set(&mut self, entity: Entity, joint: &Value) -> Result<(), String> {
        self.apply(json!({ "type": "set_joint", "id": entity.to_u64(), "joint": joint }))
    }

    /// The change of a script, which sends all the physics fields of the entity.
    fn try_set_fields(&mut self, entity: Entity, fields: &Value) -> Result<(), String> {
        self.apply(json!({ "type": "set_physics", "id": entity.to_u64(), "fields": fields }))
    }

    fn apply(&mut self, command: Value) -> Result<(), String> {
        let command: SceneCommand = serde_json::from_value(command).map_err(|e| e.to_string())?;
        apply_scene_command(&mut self.world, command)
            .map(drop)
            .map_err(|error| error.to_string())
    }

    fn set(&mut self, joint: &Value) {
        self.try_set(self.door, joint).unwrap();
    }

    fn exported(&self) -> Value {
        let scene = serde_json::to_value(export_scene(&self.world).unwrap()).unwrap();
        scene["entities"][0]["children"][0]["joint"].clone()
    }

    fn turn_door(&mut self, angle: f32) {
        let door = self.world.get_component_mut::<Transform3D>(self.door);
        door.unwrap().rotation = Quat::from_rotation_y(angle);
    }
}

fn hinge() -> Value {
    json!({
        "kind": "hinge", "anchor": [-0.5, 0.0, 0.0], "axis": [0.0, 1.0, 0.0],
        "limits_degrees": [0.0, 90.0]
    })
}

#[test]
fn a_joint_is_added_changed_and_removed() {
    let mut doorway = Doorway::new("3d");
    for joint in [
        hinge(),
        json!({ "kind": "slider", "enabled": false, "axis": [1.0, 0.0, 0.0] }),
    ] {
        doorway.set(&joint);
        assert_eq!(doorway.exported(), joint);
    }
    // The second command removes a joint that is not there.
    for _ in 0..2 {
        doorway.set(&Value::Null);
        assert_eq!(doorway.exported(), Value::Null);
    }
}

#[test]
fn a_changed_joint_keeps_its_rest_pose_and_a_new_joint_rests_where_it_is() {
    let mut doorway = Doorway::new("3d");
    doorway.set(&hinge());
    doorway.turn_door(0.5);
    let rest = doorway.exported()["rest"].clone();
    assert_eq!(rest["rotation"], json!([0.0, 0.0, 0.0, 1.0]));

    let mut wider = hinge();
    wider["limits_degrees"] = json!([0.0, 120.0]);
    doorway.set(&wider);
    assert_eq!(doorway.exported()["rest"], rest);

    doorway.set(&Value::Null);
    assert!(doorway
        .world
        .get_component::<JointRest>(doorway.door)
        .is_none());
    doorway.set(&hinge());
    assert_eq!(doorway.exported(), hinge());
}

#[test]
fn a_wrong_joint_changes_nothing() {
    for (dimension, joint, message) in [
        (
            "2d",
            json!({ "kind": "ball" }),
            "joint.kind: a 2D joint cannot be a ball. Use fixed, hinge or slider",
        ),
        (
            "3d",
            json!({ "kind": "hinge" }),
            "joint.axis: a hinge needs an axis, such as [0, 0, 1]",
        ),
        (
            "3d",
            json!({ "kind": "hinge", "axis": [0, 0, 1], "swing_degrees": 20 }),
            "joint.swing_degrees: a hinge has no swing_degrees",
        ),
    ] {
        let mut doorway = Doorway::new(dimension);
        let door = doorway.door;
        doorway.set(&json!({ "kind": "fixed" }));
        let error = doorway.try_set(door, &joint).unwrap_err();
        assert_eq!(error, format!("entity {}.{message}", door.to_u64()));
        assert_eq!(doorway.exported(), json!({ "kind": "fixed" }));
    }
}

#[test]
fn a_new_joint_needs_its_two_bodies() {
    let mut doorway = Doorway::new("3d");
    let Doorway { frame, door, .. } = doorway;
    let refused = |doorway: &mut Doorway, entity: Entity, message: &str| {
        let error = doorway.try_set(entity, &hinge()).unwrap_err();
        assert_eq!(
            error,
            format!("entity {}.joint: {message}", entity.to_u64())
        );
        assert!(doorway.world.get_component::<Joint>(entity).is_none());
    };
    refused(
        &mut doorway,
        frame,
        "a joint needs a body on an entity above it",
    );
    doorway.world.remove_component::<Body>(door);
    refused(
        &mut doorway,
        door,
        "a joint needs a body on the same entity",
    );
}

/// A script or Rust code can take the frame away in a running game.
#[test]
fn a_joint_that_lost_its_other_body_still_accepts_a_change() {
    let mut doorway = Doorway::new("3d");
    doorway.set(&hinge());
    let frame = doorway.frame;
    doorway.world.remove_component::<Body>(frame);
    let mut broken = hinge();
    broken["enabled"] = json!(false);
    doorway.set(&broken);
    let joint = doorway.world.get_component::<Joint>(doorway.door).unwrap();
    assert!(!joint.enabled);
}

#[test]
fn a_script_change_keeps_the_rest_pose_of_the_joint() {
    let mut doorway = Doorway::new("3d");
    let door = doorway.door;
    doorway.set(&hinge());
    doorway.turn_door(0.5);
    let mut changed = doorway.exported();
    changed["enabled"] = json!(false);
    let mut joint = hinge();
    joint["enabled"] = json!(false);
    doorway
        .try_set_fields(door, &json!({ "joint": joint }))
        .unwrap();
    assert_eq!(doorway.exported(), changed);

    // A change of another field does not touch the joint.
    doorway
        .try_set_fields(door, &json!({ "body": { "kind": "kinematic" } }))
        .unwrap();
    assert_eq!(doorway.exported(), changed);
}

#[test]
fn a_refused_joint_of_a_script_changes_no_physics_field() {
    let mut doorway = Doorway::new("3d");
    let Doorway { frame, door, .. } = doorway;
    doorway.set(&hinge());
    for (entity, joint, message) in [
        (
            door,
            json!({ "kind": "hinge" }),
            "joint.axis: a hinge needs an axis, such as [0, 0, 1]",
        ),
        (
            frame,
            hinge(),
            "joint: a joint needs a body on an entity above it",
        ),
    ] {
        let body = *doorway.world.get_component::<Body>(entity).unwrap();
        let fields = json!({ "body": { "kind": "kinematic" }, "joint": joint });
        let error = doorway.try_set_fields(entity, &fields).unwrap_err();
        assert_eq!(error, format!("entity {}.{message}", entity.to_u64()));
        assert_eq!(doorway.world.get_component::<Body>(entity), Some(&body));
    }
    assert_eq!(doorway.exported(), hinge());
}

/// A script can make this mix with a spawn. It is no fault of the joint above it.
#[test]
fn a_collider_that_cannot_join_the_body_does_not_stop_a_change_of_the_joint() {
    let mut doorway = Doorway::new("2d");
    let door = doorway.door;
    let mut joint = json!({ "kind": "hinge" });
    doorway.set(&joint);
    let handle = doorway.world.spawn();
    let world = &mut doorway.world;
    world.insert_component(door, Collider2D::default());
    world.insert_component(door, Transform3D::default());
    world.insert_component(handle, Transform3D::default());
    world.insert_component(handle, Collider3D::default());
    set_parent(world, handle, Some(door), KeepTransform::Local).unwrap();

    joint["enabled"] = json!(false);
    doorway
        .try_set_fields(door, &json!({ "joint": joint }))
        .unwrap();
    assert!(!doorway.world.get_component::<Joint>(door).unwrap().enabled);
}

#[test]
fn a_2d_joint_that_lost_its_own_body_keeps_its_2d_fields() {
    let mut doorway = Doorway::new("2d");
    let hinge = json!({ "kind": "hinge", "anchor": [-0.5, 0.0] });
    doorway.set(&hinge);
    doorway.world.remove_component::<Body>(doorway.door);
    let joint = joint_fields(&doorway.world, doorway.door).unwrap();
    assert_eq!(serde_json::to_value(joint).unwrap(), hinge);
}
