//! Tests how a scene load clears the world and fills it again.

use glam::{Vec2, Vec3A};
use phi_core::{Transform2D, Transform3D, World};
use phi_scene::{
    export_scene, load_scene_into_world, set_parent, Children, GlobalTransform2D,
    GlobalTransform3D, KeepTransform,
};

#[test]
fn a_load_removes_a_child_that_its_parent_no_longer_lists() {
    let mut world = World::new();
    let [parent, child] = [world.spawn(), world.spawn()];
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    world.remove_component::<Children>(parent);
    let empty_scene = export_scene(&World::new()).unwrap();

    load_scene_into_world(&mut world, &empty_scene).unwrap();

    assert_eq!(world.entity_count(), 0);
}

#[test]
fn a_load_gives_each_entity_its_world_transform_before_the_first_frame() {
    let mut source = World::new();
    let mesh = source.spawn();
    source.insert_component(mesh, Transform3D::from_xyz(1.0, 2.0, 3.0));
    let sprite = source.spawn();
    source.insert_component(sprite, Transform2D::from_xy(4.0, 5.0).with_z(2.0));
    let scene = export_scene(&source).unwrap();
    let mut world = World::new();

    let spawned = load_scene_into_world(&mut world, &scene).unwrap();

    let world_3d = world
        .get_component::<GlobalTransform3D>(spawned[0])
        .unwrap();
    assert_eq!(world_3d.0.translation, Vec3A::new(1.0, 2.0, 3.0));
    let world_2d = world
        .get_component::<GlobalTransform2D>(spawned[1])
        .unwrap();
    assert_eq!(world_2d.affine.translation, Vec2::new(4.0, 5.0));
    assert_eq!(world_2d.z, 2.0);
}
