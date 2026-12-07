//! Tests how a scene load clears the world.

use phi_core::World;
use phi_scene::{export_scene, load_scene_into_world, set_parent, Children, KeepTransform};

#[test]
fn a_load_removes_a_child_that_its_parent_no_longer_lists() {
    let mut world = World::new();
    let [parent, child] = [world.spawn(), world.spawn()];
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    world.remove_component::<Children>(parent);
    let empty_scene = export_scene(&World::new());

    load_scene_into_world(&mut world, &empty_scene).unwrap();

    assert_eq!(world.entity_count(), 0);
}
