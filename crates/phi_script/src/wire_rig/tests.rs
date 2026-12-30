#[path = "../../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;
#[path = "../../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

// The cloth model loads these modules too, and a file must load as one module only.
use cloth_character::{animation, glb};

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, EntityHashMap, Name, World};
use phi_scene::{
    apply_scene_command, load_scene_into_world, ClothEnabled, CollisionLayerNames, GltfLoader,
    Model, RagdollsEnabled, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

use super::{read_rig_updates, AcceptedRigs};
use crate::bridge::{
    apply_runtime_commands, serialize_world_entities, CommandEffects, RuntimeCommand,
};
use crate::command_error::CommandError;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;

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
            "model": MODEL,
            "state": state,
            "settled": false,
            "cloth": null,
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

/// Applies one op of a script. Gives the rig id that the op names, and the error of the op.
fn apply(world: &mut World, ids: &EntityHashMap<i64>, op: Value) -> (Option<i64>, Option<String>) {
    let mut js_to_world = ids.iter().map(|(&entity, &id)| (id, entity)).collect();
    let mut world_to_js = ids.clone();
    let command: RuntimeCommand = serde_json::from_value(op).unwrap();
    let rig_id = command.rig_id();
    let errors = apply_runtime_commands(
        world,
        &mut js_to_world,
        &mut world_to_js,
        &mut Vec::new(),
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        vec![command],
    );
    (rig_id, errors.first().map(CommandError::to_string))
}

fn state(world: &World, ids: &EntityHashMap<i64>) -> Value {
    updates(world, ids, &AcceptedRigs::default(), false)[0]["rig"]["state"].clone()
}

#[test]
fn the_ops_of_a_script_start_and_stop_a_ragdoll_and_name_their_rig() {
    let (mut world, ids) = world();
    let body = ids[&named(&world, "Body")];
    let start = json!({ "op": "start_ragdoll", "id": body, "from": "Chest", "strength": 0.5 });
    assert_eq!(apply(&mut world, &ids, start), (Some(body), None));
    assert_eq!(state(&world, &ids), "powered");
    let stop = json!({ "op": "stop_ragdoll", "id": body, "blend": 0.3 });
    assert_eq!(apply(&mut world, &ids, stop), (Some(body), None));
    assert_eq!(state(&world, &ids), "blending");
    let refused = json!({ "op": "start_ragdoll", "id": body, "strength": 2 });
    let (rig_id, error) = apply(&mut world, &ids, refused);
    assert_eq!(rig_id, Some(body));
    assert!(
        error
            .as_deref()
            .is_some_and(|error| error.contains("It got 2.")),
        "{error:?}"
    );
}

#[test]
fn a_prefab_node_gives_the_scripts_the_parts_of_its_rig() {
    let expanded = phi_scene::ExpandedPrefabNode {
        parent_index: None,
        entity: phi_scene::EntityNode::default(),
        animator: None,
        animator_targets: Vec::new(),
        rig: Some(phi_scene::PrefabRig {
            model: phi_scene::ModelPath::new(MODEL).unwrap(),
            parts: vec![phi_scene::PrefabRigPart {
                node: 2,
                bone: "Hips".to_owned(),
                above: None,
            }],
            cloth: Some(vec!["cape".to_owned()]),
        }),
    };
    let node = serde_json::to_value(crate::wire_prefab::WirePrefabNode::from(&expanded)).unwrap();
    let parts = json!([{ "node": 2, "bone": "Hips", "above": null }]);
    let cloth = json!([{ "name": "cape", "enabled": true }]);
    assert_eq!(
        node["rig"],
        json!({ "model": MODEL, "parts": parts, "cloth": cloth })
    );
}

const CLOTH_MODEL: &str = "assets/models/cloth.glb";

/// The cloth test model with its two tails, with the cloth plugin on, and the ids of the scripts.
fn cloth_world() -> (World, EntityHashMap<i64>) {
    let reader = MemoryReader::default();
    reader
        .insert(
            CLOTH_MODEL,
            cloth_character::cloth_character(cloth_character::TAIL_ROWS),
        )
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(CLOTH_MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(CollisionLayerNames::new(vec!["cloth".into()]).unwrap());
    world.insert_resource(ClothEnabled);
    let tail = |name: &str, tail: char| {
        json!({
            "name": name,
            "bones": cloth_character::tail_bones(tail, cloth_character::TAIL_ROWS),
            "columns": cloth_character::TAIL_COLUMNS,
            "pinned_rows": 3,
        })
    };
    let rig = json!({ "layers": ["cloth"], "mask": [], "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')] });
    let model = json!({ "name": "Body", "model": CLOTH_MODEL, "physics_rig": rig });
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": 25, "entities": [model] })).unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    let mut ids = EntityHashMap::default();
    serialize_world_entities(&world, &mut ids, &mut Default::default(), &mut 1, 0).unwrap();
    (world, ids)
}

fn cloth(world: &World, ids: &EntityHashMap<i64>) -> Value {
    updates(world, ids, &AcceptedRigs::default(), false)[0]["rig"]["cloth"].clone()
}

#[test]
fn a_rig_with_cloth_gives_the_scripts_each_piece_with_its_state() {
    let (world, ids) = cloth_world();
    assert_eq!(
        cloth(&world, &ids),
        json!([{ "name": "tail_a", "enabled": true }, { "name": "tail_b", "enabled": true }])
    );
    let first = &updates(&world, &ids, &AcceptedRigs::default(), false)[0]["rig"];
    assert_eq!(first["parts"], json!([]));
    assert_eq!(first["state"], "off");
}

#[test]
fn the_cloth_op_of_a_script_changes_a_piece_and_names_its_rig() {
    let (mut world, ids) = cloth_world();
    let body = ids[&named(&world, "Body")];
    let off = json!({ "op": "set_cloth", "id": body, "cloth": "tail_a", "enabled": false });
    assert_eq!(apply(&mut world, &ids, off), (Some(body), None));
    assert_eq!(
        cloth(&world, &ids)[0],
        json!({ "name": "tail_a", "enabled": false })
    );

    let set = json!({
        "op": "set_cloth", "id": body, "cloth": "tail_b",
        "set": { "stretch_stiffness": 0.5, "mask": ["cloth"] }, "reset": true,
    });
    assert_eq!(apply(&mut world, &ids, set), (Some(body), None));

    let unknown = json!({ "op": "set_cloth", "id": body, "cloth": "tail_c", "reset": true });
    let (rig_id, error) = apply(&mut world, &ids, unknown);
    assert_eq!(rig_id, Some(body));
    assert_eq!(
        error.as_deref(),
        Some("The rig of assets/models/cloth.glb has no cloth tail_c. Did you mean tail_a?")
    );
    let gone = json!({ "op": "set_cloth", "id": 999, "cloth": "tail_a", "reset": true });
    assert_eq!(
        apply(&mut world, &ids, gone).1.as_deref(),
        Some("the scripts cannot change the cloth of unknown entity 999")
    );
}
