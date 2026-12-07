//! Tests how the command bus removes an entity.

use phi_core::World;
use phi_scene::{
    apply_scene_command, set_parent, Children, KeepTransform, SceneCommand, SceneCommandResult,
    SceneError,
};

#[test]
fn the_despawn_command_removes_the_tree_of_the_entity() {
    let mut world = World::new();
    let [root, entity, child, grandchild] =
        [world.spawn(), world.spawn(), world.spawn(), world.spawn()];
    for (child, parent) in [(entity, root), (child, entity), (grandchild, child)] {
        set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    }
    let id = entity.to_u64();

    let result = apply_scene_command(&mut world, SceneCommand::DespawnEntity { id }).unwrap();

    assert!(matches!(result, SceneCommandResult::Despawned { id: gone } if gone == id));
    assert!(!world.is_alive(child) && !world.is_alive(grandchild));
    assert!(world.get_component::<Children>(root).is_none());
}

#[test]
fn the_despawn_command_refuses_an_unknown_entity() {
    let mut world = World::new();
    let entity = world.spawn();
    world.despawn(entity);
    let id = entity.to_u64();

    let error = apply_scene_command(&mut world, SceneCommand::DespawnEntity { id }).unwrap_err();

    assert!(matches!(error, SceneError::EntityNotFound(missing) if missing == id));
}
