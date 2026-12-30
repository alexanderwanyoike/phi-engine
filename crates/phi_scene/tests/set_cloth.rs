//! `SetCloth` changes the live state of a piece of cloth: `reset`, then `set`, then `enabled`. A
//! new rig keeps the state of each piece that it does not change (HLDD 8.2).

#[path = "gltf_fixture/cloth_character.rs"]
mod cloth_character;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, Name, Transform3D, World};
use phi_scene::{
    apply_scene_command, load_scene_into_world, Body, ClipPose, ClothEnabled, ClothPatch,
    Collider3D, CollisionLayerNames, GltfLoader, Model, RigCloth, RigClothPiece, SceneCommand,
    SceneDocument,
};
use serde_json::{json, Value};

use cloth_character::{cloth_character, tail_bones, TAIL_COLUMNS, TAIL_ROWS};

const MODEL: &str = "assets/models/cloth.glb";
/// The free bones of a tail start after its 3 pinned rows.
const FREE: usize = 3 * TAIL_COLUMNS;

fn tail(name: &str, tail: char) -> Value {
    json!({
        "name": name,
        "bones": tail_bones(tail, TAIL_ROWS),
        "columns": TAIL_COLUMNS,
        "pinned_rows": 3
    })
}

/// A world with the model `Body`, with two tails, and an entity `Floor` with no model.
fn world() -> World {
    let reader = MemoryReader::default();
    reader.insert(MODEL, cloth_character(TAIL_ROWS)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let layers = vec!["parts".into(), "cloth".into(), "world".into()];
    world.insert_resource(CollisionLayerNames::new(layers).unwrap());
    world.insert_resource(ClothEnabled);
    let rig = json!({ "layers": ["cloth"], "mask": ["world"], "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')] });
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 25,
        "entities": [
            { "name": "Body", "model": MODEL, "physics_rig": rig },
            { "name": "Floor" }
        ]
    }))
    .unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    world
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found.map(|(entity, _)| entity).unwrap()
}

fn set_cloth(world: &mut World, entity: &str, args: Value) -> Result<(), String> {
    let mut command = json!({ "type": "set_cloth", "id": named(world, entity).to_u64() });
    command
        .as_object_mut()
        .unwrap()
        .extend(args.as_object().unwrap().clone());
    let command: SceneCommand =
        serde_json::from_value(command).map_err(|error| error.to_string())?;
    apply_scene_command(world, command)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn piece(world: &World, index: usize) -> RigClothPiece {
    let cloth = world
        .get_component::<RigCloth>(named(world, "Body"))
        .unwrap();
    cloth.pieces[index].clone()
}

fn state(piece: &RigClothPiece) -> (bool, u64, u64) {
    (piece.enabled, piece.tune, piece.restart)
}

#[test]
fn set_cloth_runs_reset_then_set_then_enabled() {
    let mut world = world();
    set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_a", "set": { "damping": 2 } }),
    )
    .unwrap();
    let tail_a = piece(&world, 0);
    assert_eq!(
        tail_a.patch,
        ClothPatch {
            damping: Some(2.0),
            ..ClothPatch::default()
        }
    );
    assert_eq!(state(&tail_a), (true, 1, 0));

    let both =
        json!({ "cloth": "tail_a", "reset": true, "set": { "mass": 0.5 }, "enabled": false });
    set_cloth(&mut world, "Body", both).unwrap();
    let tail_a = piece(&world, 0);
    assert_eq!(
        tail_a.patch,
        ClothPatch {
            mass: Some(0.5),
            ..ClothPatch::default()
        }
    );
    assert_eq!(state(&tail_a), (false, 2, 0));

    set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_a", "enabled": true }),
    )
    .unwrap();
    assert_eq!(state(&piece(&world, 0)), (true, 2, 1));
    set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_a", "enabled": true }),
    )
    .unwrap();
    assert_eq!(
        state(&piece(&world, 0)),
        (true, 2, 1),
        "a piece that is on does not restart"
    );

    set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_a", "reset": true }),
    )
    .unwrap();
    let tail_a = piece(&world, 0);
    assert_eq!(tail_a.patch, ClothPatch::default());
    assert_eq!(state(&tail_a), (true, 3, 1));

    let tail_b = piece(&world, 1);
    assert_eq!(tail_b.patch, ClothPatch::default());
    assert_eq!(state(&tail_b), (true, 0, 0));
}

#[test]
fn a_set_merges_with_the_values_of_the_last_set() {
    let mut world = world();
    set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_b", "set": { "damping": 2 } }),
    )
    .unwrap();
    let set = json!({ "cloth": "tail_b", "set": { "mass": 1, "mask": ["parts"] } });
    set_cloth(&mut world, "Body", set).unwrap();
    let patch = ClothPatch {
        damping: Some(2.0),
        mass: Some(1.0),
        mask: Some(vec!["parts".into()]),
        ..ClothPatch::default()
    };
    assert_eq!(piece(&world, 1).patch, patch);
}

#[test]
fn an_empty_set_changes_nothing() {
    let mut world = world();
    set_cloth(&mut world, "Body", json!({ "cloth": "tail_a", "set": {} })).unwrap();
    assert_eq!(state(&piece(&world, 0)), (true, 0, 0));
}

#[test]
fn a_bad_value_gives_the_message_of_the_rig_file_and_changes_nothing() {
    let mut world = world();
    set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_a", "set": { "damping": 2 } }),
    )
    .unwrap();
    let before = piece(&world, 0);
    let id = named(&world, "Body").to_u64();
    for (set, message) in [
        (
            json!({ "stretch_stiffness": 0 }),
            "physics_rig.cloth[0].stretch_stiffness: needs a value above 0 up to 1. It got 0",
        ),
        (
            json!({ "damping": -1 }),
            "physics_rig.cloth[0].damping: needs a damping of 0 or more. It got -1",
        ),
        (
            json!({ "mass": 0 }),
            "physics_rig.cloth[0].mass: needs a mass above 0 in kilograms. It got 0",
        ),
        (
            json!({ "mask": ["world", "wrold"] }),
            "physics_rig.cloth[0].mask[1]: unknown collision layer \"wrold\"",
        ),
    ] {
        let args = json!({ "cloth": "tail_a", "reset": true, "set": set, "enabled": false });
        assert_eq!(
            set_cloth(&mut world, "Body", args).unwrap_err(),
            format!("entity {id}.{message}")
        );
        assert_eq!(piece(&world, 0), before);
    }
}

#[test]
fn a_set_does_not_take_an_unknown_value() {
    let mut world = world();
    let error = set_cloth(
        &mut world,
        "Body",
        json!({ "cloth": "tail_a", "set": { "stiffnes": 1 } }),
    );
    assert!(error.unwrap_err().contains("unknown field `stiffnes`"));
}

#[test]
fn an_unknown_piece_gives_the_nearest_name_or_the_list() {
    let mut world = world();
    assert_eq!(
        set_cloth(
            &mut world,
            "Body",
            json!({ "cloth": "tail_c", "enabled": false })
        )
        .unwrap_err(),
        format!("The rig of {MODEL} has no cloth tail_c. Did you mean tail_a?")
    );
    assert_eq!(
        set_cloth(
            &mut world,
            "Body",
            json!({ "cloth": "scarf", "enabled": false })
        )
        .unwrap_err(),
        format!("The rig of {MODEL} has no cloth scarf. It has tail_a, tail_b.")
    );
}

#[test]
fn an_entity_with_no_cloth_or_the_plugin_off_gives_an_error() {
    let mut world = world();
    let floor = named(&world, "Floor").to_u64();
    assert_eq!(
        set_cloth(
            &mut world,
            "Floor",
            json!({ "cloth": "tail_a", "enabled": false })
        )
        .unwrap_err(),
        format!(
            "entity {floor} is no model with cloth. Give its model placement a physics_rig with a \
             cloth list."
        )
    );
    world.remove_resource::<ClothEnabled>();
    assert_eq!(
        set_cloth(
            &mut world,
            "Body",
            json!({ "cloth": "tail_a", "enabled": false })
        )
        .unwrap_err(),
        "SetCloth needs the cloth plugin. Set cloth = true in [plugins] of phi.toml."
    );
}

#[test]
fn a_command_cannot_change_the_physics_of_a_free_bone_of_cloth() {
    let mut world = world();
    let bones = tail_bones('A', TAIL_ROWS);
    let free = bones.last().unwrap();
    let id = named(&world, free).to_u64();
    let commands = [
        (
            "body",
            SceneCommand::SetBody {
                id,
                body: Some(Body::default()),
            },
        ),
        (
            "collider3d",
            SceneCommand::SetCollider3D {
                id,
                collider: Some(Collider3D::default()),
            },
        ),
    ];
    for (field, command) in commands {
        let error = apply_scene_command(&mut world, command).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "entity {id}.{field}: entity {id} is the free bone {free} of the cloth tail_a. \
                 Change the physics_rig field of its model."
            )
        );
    }
    assert!(world.get_component::<Body>(Entity::from_u64(id)).is_none());
    let pinned = named(&world, &bones[0]).to_u64();
    let body = SceneCommand::SetBody {
        id: pinned,
        body: Some(Body::default()),
    };
    let error = apply_scene_command(&mut world, body).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("cannot keep the physics of a model"),
        "a bone of a pinned row has the refusal of each bone: {error}"
    );
}

fn set_rig(world: &mut World, pieces: Vec<Value>) -> Result<(), String> {
    set_rig_file(
        world,
        json!({ "layers": ["cloth"], "mask": ["world"], "cloth": pieces }),
    )
}

fn set_rig_file(world: &mut World, rig: Value) -> Result<(), String> {
    let id = named(world, "Body").to_u64();
    let command = json!({ "type": "set_physics_rig", "id": id, "rig": rig });
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn changed_tail_b() -> Value {
    let mut tail_b = tail("tail_b", 'B');
    tail_b["damping"] = json!(2);
    tail_b
}

#[test]
fn a_rig_with_only_cloth_needs_no_ragdoll_plugin() {
    let mut world = world();
    assert_eq!(
        set_rig(&mut world, vec![tail("tail_a", 'A'), changed_tail_b()]),
        Ok(())
    );
    assert_eq!(piece(&world, 1).file.damping, 2.0);
}

#[test]
fn a_new_rig_restarts_each_piece_that_it_changes_and_keeps_the_others() {
    let mut world = world();
    let off_and_tuned = json!({ "enabled": false, "set": { "damping": 8 } });
    for name in ["tail_a", "tail_b"] {
        let mut args = off_and_tuned.clone();
        args["cloth"] = json!(name);
        set_cloth(&mut world, "Body", args).unwrap();
    }
    let (tail_a, tail_b) = (piece(&world, 0), piece(&world, 1));
    // The clip owns the last free bone of tail_a, as after a stop of the piece, and the other
    // free bone has a clip pose of the walk.
    let given_back = *tail_a.bones.last().unwrap();
    world.remove_component::<ClipPose>(given_back);
    let walking = tail_a.bones[FREE];
    let mut pose = world.get_component::<ClipPose>(walking).unwrap().0;
    pose.position.x += 0.5;
    world.insert_component(walking, ClipPose(pose));

    set_rig(&mut world, vec![tail("tail_a", 'A'), changed_tail_b()]).unwrap();

    assert_eq!(
        piece(&world, 0),
        tail_a,
        "the piece that did not change stays"
    );
    assert!(world.get_component::<ClipPose>(given_back).is_none());
    assert_eq!(
        world.get_component::<ClipPose>(walking),
        Some(&ClipPose(pose))
    );
    let new_b = piece(&world, 1);
    assert_eq!(new_b.file.damping, 2.0);
    assert_eq!(new_b.patch, ClothPatch::default(), "its set() values go");
    assert_eq!(state(&new_b), (false, tail_b.tune, tail_b.restart + 1));
    assert_eq!(new_b.bones, tail_b.bones);
    for &bone in &new_b.bones[FREE..] {
        let pose = world.get_component::<ClipPose>(bone);
        assert!(
            pose.is_none(),
            "the clip owns the bones of a piece that is off"
        );
    }
}

#[test]
fn a_new_rig_with_no_piece_gives_its_free_bones_back_to_the_clip() {
    let mut world = world();
    let tuned = json!({ "cloth": "tail_a", "set": { "damping": 8 } });
    set_cloth(&mut world, "Body", tuned).unwrap();
    let tail_a = piece(&world, 0);
    let free_b = piece(&world, 1).bones[FREE..].to_vec();
    let clip_poses: Vec<ClipPose> = free_b
        .iter()
        .map(|&bone| *world.get_component::<ClipPose>(bone).unwrap())
        .collect();

    set_rig(&mut world, vec![tail("tail_a", 'A')]).unwrap();

    let cloth = world
        .get_component::<RigCloth>(named(&world, "Body"))
        .unwrap();
    assert_eq!(cloth.pieces, [tail_a]);
    for (&bone, ClipPose(pose)) in free_b.iter().zip(clip_poses) {
        assert!(world.get_component::<ClipPose>(bone).is_none());
        assert_eq!(world.get_component::<Transform3D>(bone), Some(&pose));
    }
}

#[test]
fn a_new_mask_of_the_rig_restarts_each_piece_with_no_mask_of_its_own() {
    let mut world = world();
    let mut tail_b = tail("tail_b", 'B');
    tail_b["mask"] = json!(["world"]);
    set_rig(&mut world, vec![tail("tail_a", 'A'), tail_b.clone()]).unwrap();
    let (tail_a, kept) = (piece(&world, 0), piece(&world, 1));
    let rig = json!({ "layers": ["cloth"], "mask": ["world", "parts"], "cloth": [tail("tail_a", 'A'), tail_b] });
    set_rig_file(&mut world, rig).unwrap();
    assert_eq!(piece(&world, 0).restart, tail_a.restart + 1);
    assert_eq!(piece(&world, 1), kept, "a piece with its own mask keeps it");
}

#[test]
fn a_piece_that_stays_takes_the_fields_of_the_new_file() {
    let mut world = world();
    let tuned = json!({ "cloth": "tail_a", "enabled": false, "set": { "damping": 8 } });
    set_cloth(&mut world, "Body", tuned).unwrap();
    let before = piece(&world, 0);
    let mut own = tail("tail_a", 'A');
    own["layers"] = json!(["cloth"]);
    own["mask"] = json!(["world"]);

    // The rig gets new layers and a new mask, and the piece gets the old ones as its own.
    let rig = json!({ "layers": ["parts"], "mask": ["world", "parts"], "cloth": [own] });
    set_rig_file(&mut world, rig).unwrap();
    let kept = piece(&world, 0);
    assert_eq!(kept.file.layers, Some(vec!["cloth".into()]));
    assert_eq!(kept.file.mask, Some(vec!["world".into()]));
    assert_eq!(
        (&kept.bones, &kept.patch, state(&kept)),
        (&before.bones, &before.patch, state(&before)),
        "the piece stays"
    );

    // The piece loses its own layers and mask, and the rig has the same ones again.
    set_rig(&mut world, vec![tail("tail_a", 'A')]).unwrap();
    let kept = piece(&world, 0);
    assert_eq!((&kept.file.layers, &kept.file.mask), (&None, &None));
    assert_eq!(
        (&kept.bones, &kept.patch, state(&kept)),
        (&before.bones, &before.patch, state(&before)),
        "the piece stays"
    );
}
