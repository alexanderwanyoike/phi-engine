#[path = "../../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, EntityHashMap, Name, World};
use phi_scene::{
    apply_scene_command, load_scene_into_world, CollisionLayerNames, GltfLoader, Model,
    RagdollsEnabled, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

use super::{read_rig_updates, AcceptedRigs};
use crate::bridge::serialize_world_entities;

const MODEL: &str = "assets/models/rig.glb";

/// A model with Hips, Chest below Hips and LeftArm below Chest. The ids of the scripts.
fn world() -> (World, EntityHashMap<i64>) {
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
    world.insert_resource(CollisionLayerNames::new(vec!["parts".into()]).unwrap());
    world.insert_resource(RagdollsEnabled);
    let part = |bone: &str, joint: Value| json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2, "joint": joint });
    let rig = json!({ "layers": ["parts"], "mask": ["parts"], "parts": [
        { "bone": "Hips", "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 },
        part("Chest", json!({ "kind": "ball" })),
        part("LeftArm", json!({ "kind": "ball" })),
    ] });
    let model = json!({ "name": "Body", "model": MODEL, "physics_rig": rig });
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 24, "entities": [model] })).unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    let mut ids = EntityHashMap::default();
    serialize_world_entities(&world, &mut ids, &mut Default::default(), &mut 1, 0).unwrap();
    (world, ids)
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn updates(world: &World, ids: &EntityHashMap<i64>, accepted: &AcceptedRigs, retry: bool) -> Value {
    serde_json::to_value(read_rig_updates(world, None, ids, accepted, retry).updates).unwrap()
}

fn rig(world: &World, ids: &EntityHashMap<i64>, state: &str, kind: &str) -> Value {
    let id = |name| ids[&named(world, name)];
    let started = state != "off";
    json!([{
        "id": id("Body"),
        "rig": {
            "state": state,
            "settled": false,
            "parts": [
                { "id": id("Hips"), "bone": "Hips", "above": null, "started": started, "kind": kind },
                { "id": id("Chest"), "bone": "Chest", "above": 0, "started": started, "kind": kind },
                { "id": id("LeftArm"), "bone": "LeftArm", "above": 1, "started": started, "kind": kind },
            ]
        }
    }])
}

#[test]
fn a_rig_goes_to_the_scripts_once_and_again_after_a_change_or_a_failed_step() {
    let (mut world, ids) = world();
    let first = read_rig_updates(&world, None, &ids, &AcceptedRigs::default(), false);
    assert_eq!(
        serde_json::to_value(&first.updates).unwrap(),
        rig(&world, &ids, "off", "kinematic")
    );
    let accepted = first.current;
    assert_eq!(updates(&world, &ids, &accepted, false), json!([]));
    assert_eq!(
        updates(&world, &ids, &accepted, true),
        rig(&world, &ids, "off", "kinematic")
    );
    let id = named(&world, "Body").to_u64();
    let start = json!({ "type": "start_ragdoll", "id": id });
    apply_scene_command(
        &mut world,
        serde_json::from_value::<SceneCommand>(start).unwrap(),
    )
    .unwrap();
    assert_eq!(
        updates(&world, &ids, &accepted, false),
        rig(&world, &ids, "limp", "dynamic")
    );
}
