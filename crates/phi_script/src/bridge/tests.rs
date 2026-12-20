use super::*;
use crate::entity_write::EntityWrite;
use crate::wire_transforms::WireTransform3D;
use phi_core::{Quat, Transform3D};
use phi_scene::{set_parent, KeepTransform};

#[test]
fn a_spawn_with_an_unknown_collider_layer_does_not_make_an_entity() {
    let mut world = World::new();
    let mut js_to_world = HashMap::new();
    let mut world_to_js = EntityHashMap::default();
    let mut spawned = Vec::new();
    let command: RuntimeCommand = serde_json::from_value(serde_json::json!({
        "op": "spawn",
        "local_id": -1,
        "name": "Bad spawn",
        "collider3d": {"layers": ["ghost"]}
    }))
    .unwrap();
    let errors = apply_runtime_commands(
        &mut world,
        &mut js_to_world,
        &mut world_to_js,
        &mut spawned,
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        vec![command],
    );
    assert_eq!(errors.len(), 1, "a spawn with an unknown layer must fail");
    let error = errors[0].to_string();
    assert!(error.contains("ghost"), "{error}");
    assert!(error.contains("spawn"), "{error}");
    assert!(error.contains("collider3d.layers[0]"), "{error}");
    assert_eq!(world.entity_count(), 0);
    assert!(js_to_world.is_empty() && world_to_js.is_empty() && spawned.is_empty());
}

#[test]
fn a_raw_sync_keeps_the_old_rotation_and_applies_position_and_scale() {
    let mut world = World::new();
    let entity = world.spawn();
    let old_rotation = Quat::from_rotation_x(0.5);
    world.insert_component(entity, Transform3D::default().with_rotation(old_rotation));
    let command = serde_json::from_str(
        r#"{"op":"sync_entity","id":1,"transform3d":{
                "x":2,"y":3,"z":4,"rotation":[0,0,0,0],"scale_x":5,"scale_y":6,"scale_z":7
            }}"#,
    )
    .unwrap();

    let errors = apply_runtime_commands(
        &mut world,
        &mut HashMap::from([(1, entity)]),
        &mut EntityHashMap::from_iter([(entity, 1)]),
        &mut Vec::new(),
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        vec![command],
    );

    assert!(matches!(&errors[..], [CommandError::Rotation(error)] if error.id == 1));
    let transform = world.get_component::<Transform3D>(entity).unwrap();
    assert_eq!(transform.rotation, old_rotation);
    assert_eq!(transform.position, Vec3::new(2.0, 3.0, 4.0));
    assert_eq!(transform.scale, Vec3::new(5.0, 6.0, 7.0));
}

#[test]
fn a_despawn_forgets_the_script_ids_of_the_removed_tree() {
    let mut world = World::new();
    let [root, child, grandchild] = [world.spawn(), world.spawn(), world.spawn()];
    set_parent(&mut world, child, Some(root), KeepTransform::Local).unwrap();
    set_parent(&mut world, grandchild, Some(child), KeepTransform::Local).unwrap();
    let mut js_to_world = HashMap::from([(1, root), (2, child), (3, grandchild)]);
    let mut world_to_js = EntityHashMap::from_iter([(root, 1), (child, 2), (grandchild, 3)]);

    let errors = apply_runtime_commands(
        &mut world,
        &mut js_to_world,
        &mut world_to_js,
        &mut Vec::new(),
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        vec![RuntimeCommand::Despawn { id: 1 }],
    );

    assert!(errors.is_empty());
    assert!(js_to_world.is_empty());
    assert!(world_to_js.is_empty());
}

#[test]
fn script_entity_tree_ids_follow_child_order_when_slots_are_reused() {
    let mut world = World::new();
    let earlier = world.spawn();
    let free = world.spawn();
    let parent = world.spawn();
    let sibling = world.spawn();
    assert!(world.despawn(free));
    let child = world.spawn();
    set_parent(&mut world, sibling, Some(parent), KeepTransform::Local).unwrap();
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    let mut world_to_js = EntityHashMap::default();
    let mut js_to_world = HashMap::new();
    let mut next_id = 1;

    for _ in 0..2 {
        let wire =
            serialize_world_entities(&world, &mut world_to_js, &mut js_to_world, &mut next_id, 0)
                .unwrap();
        let wire = serde_json::to_value(wire).unwrap();
        assert_eq!(
            [1, 2, 3, 4].map(|id| js_to_world[&id]),
            [earlier, parent, sibling, child]
        );
        assert_eq!(wire[0]["parent"], serde_json::Value::Null);
        assert_eq!(wire[1]["parent"], serde_json::Value::Null);
        assert_eq!(wire[2]["parent"], 2);
        assert_eq!(wire[3]["parent"], 2);
    }
}

#[test]
fn a_failed_step_resends_pending_children_in_the_current_tree_order() {
    let mut world = World::new();
    let [root, first, second] = [world.spawn(), world.spawn(), world.spawn()];
    set_parent(&mut world, first, Some(root), KeepTransform::Local).unwrap();
    set_parent(&mut world, second, Some(root), KeepTransform::Local).unwrap();
    let mut world_to_js = EntityHashMap::default();
    let mut js_to_world = HashMap::new();
    let mut next_id = 1;
    let mut send = |world: &World| -> Vec<i64> {
        serialize_world_entities(world, &mut world_to_js, &mut js_to_world, &mut next_id, 0)
            .unwrap()
            .iter()
            .map(|wire| wire.id)
            .collect()
    };

    assert_eq!(send(&world), [1, 2, 3]);
    set_parent(&mut world, first, Some(root), KeepTransform::Local).unwrap();
    assert_eq!(send(&world), [1, 3, 2]);
}

#[test]
fn each_entity_is_sent_in_full_until_the_scripts_accept_it() {
    let mut world = World::new();
    let mut world_to_js = EntityHashMap::default();
    let mut js_to_world = HashMap::new();
    let mut next_id = 1;
    let mut send = |world: &World, last_accepted_id: i64| -> Vec<i64> {
        serialize_world_entities(
            world,
            &mut world_to_js,
            &mut js_to_world,
            &mut next_id,
            last_accepted_id,
        )
        .unwrap()
        .iter()
        .map(|entity| entity.id)
        .collect()
    };

    let first = world.spawn();
    world.spawn();
    assert_eq!(send(&world, 0), [1, 2]);
    assert_eq!(send(&world, 0), [1, 2]);
    assert!(send(&world, 2).is_empty());

    // Entity 4 uses the first slot again, so it comes before entity 3 in root order.
    world.spawn();
    assert_eq!(send(&world, 2), [3]);
    world.despawn(first);
    world.spawn();
    assert_eq!(send(&world, 2), [4, 3]);
}

#[test]
fn a_3d_transform_write_to_a_dead_entity_gives_the_command_error() {
    let mut world = World::new();
    let entity = world.spawn();
    world.despawn(entity);
    let transform: WireTransform3D = serde_json::from_value(serde_json::json!({
        "x": 1, "y": 2, "z": 3, "rotation": [0, 0, 0, 1],
        "scale_x": 1, "scale_y": 1, "scale_z": 1
    }))
    .unwrap();

    let write = EntityWrite {
        transform3d: Some(transform),
        ..Default::default()
    };

    let error = write.apply(&mut world, entity, 1).unwrap_err();

    assert!(
        matches!(error, CommandError::Mutation(SceneError::EntityNotFound(id)) if id == entity.to_u64()),
        "{error}"
    );
}
