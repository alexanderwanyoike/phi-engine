//! A model with a physics rig for the tests of the ragdoll commands.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

#[path = "../gltf_fixture/animation.rs"]
mod animation;
#[path = "../gltf_fixture/glb.rs"]
mod glb;
#[path = "../gltf_fixture/rig.rs"]
mod rig;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, Name, Transform3D, World};
use phi_scene::{
    apply_scene_command, load_scene_into_world, Body, BodyKind, ClipPose, CollisionLayerNames,
    GltfLoader, Model, RagdollsEnabled, SceneCommand, SceneCommandResult, SceneDocument,
};
use serde_json::{json, Value};

pub const MODEL: &str = "assets/models/rig.glb";
pub const PARTS: [&str; 3] = ["Hips", "Chest", "LeftArm"];
/// Bones between and below the parts, which keep their clip.
pub const ANIMATED: [&str; 3] = ["Spine", "LeftForeArm", "LeftUpLeg"];

pub fn world(ragdolls: bool) -> World {
    let reader = MemoryReader::default();
    let (root, bytes) = rig::rig();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(CollisionLayerNames::new(vec!["parts".into(), "world".into()]).unwrap());
    if ragdolls {
        world.insert_resource(RagdollsEnabled);
    }
    world
}

pub fn part(bone: &str, joint: Option<Value>) -> Value {
    let mut part = json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 });
    if let Some(joint) = joint {
        part["joint"] = joint;
    }
    part
}

pub fn rig_of(parts: Vec<Value>) -> Value {
    json!({ "layers": ["parts"], "mask": ["world"], "parts": parts })
}

/// Hips has no joint, Chest a ball and LeftArm a hinge. Spine between Hips and Chest has no part.
pub fn full_rig() -> Value {
    rig_of(vec![
        part("Hips", None),
        part(
            "Chest",
            Some(json!({ "kind": "ball", "swing_degrees": 40 })),
        ),
        part(
            "LeftArm",
            Some(json!({ "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-90, 10] })),
        ),
    ])
}

pub fn load(world: &mut World, rig: Option<Value>) -> Entity {
    let mut model = json!({ "name": "Body", "model": MODEL });
    if let Some(rig) = rig {
        model["physics_rig"] = rig;
    }
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 24, "entities": [model] })).unwrap();
    load_scene_into_world(world, &scene).unwrap();
    named(world, "Body")
}

pub fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

/// A ragdoll command as RPC and the scripts give it.
pub fn command(world: &mut World, model: Entity, mut command: Value) -> Result<(), String> {
    let id = model.to_u64();
    command["id"] = json!(id);
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    match apply_scene_command(world, command) {
        Ok(SceneCommandResult::Updated { id: updated }) if updated == id => Ok(()),
        Ok(other) => panic!("{other:?}"),
        Err(error) => Err(error.to_string()),
    }
}

pub fn start(world: &mut World, model: Entity) -> Result<(), String> {
    command(world, model, json!({ "type": "start_ragdoll" }))
}

pub fn transform(world: &World, name: &str) -> Transform3D {
    *world
        .get_component::<Transform3D>(named(world, name))
        .unwrap()
}

pub fn kind(world: &World, name: &str) -> Option<BodyKind> {
    world
        .get_component::<Body>(named(world, name))
        .map(|body| body.kind)
}

pub fn clip_pose(world: &World, name: &str) -> Option<ClipPose> {
    world.get_component::<ClipPose>(named(world, name)).copied()
}
