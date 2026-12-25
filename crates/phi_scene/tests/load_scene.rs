//! Tests how a scene load clears the world and fills it again.

use glam::{Vec2, Vec3A};
use phi_core::{Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    export_scene, load_scene_into_world, set_parent, BodyImpulse2D, BodyImpulse3D, BodyImpulses2D,
    BodyImpulses3D, BodyPose2D, BodyPose3D, BodyPoses2D, BodyPoses3D, Children, GlobalTransform2D,
    GlobalTransform3D, InterpolatedPose2D, KeepTransform, PhysicsTeleport2D,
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

#[test]
fn a_load_removes_the_physics_data_of_the_old_scene_in_2d_and_3d() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(entity, InterpolatedPose2D::new(Transform2D::default()));
    world.insert_component(entity, PhysicsTeleport2D);
    world.insert_resource(BodyImpulses2D(vec![BodyImpulse2D {
        entity,
        impulse: Vec2::ONE,
        at: None,
    }]));
    world.insert_resource(BodyImpulses3D(vec![BodyImpulse3D {
        entity,
        impulse: Vec3::ONE,
        at: None,
    }]));
    world.insert_resource(BodyPoses2D(vec![BodyPose2D {
        entity,
        position: Vec2::ONE,
        rotation: 1.0,
        linear_velocity: Vec2::ZERO,
        angular_velocity: 0.0,
    }]));
    world.insert_resource(BodyPoses3D(vec![BodyPose3D {
        entity,
        position: Vec3::ONE,
        rotation: Default::default(),
        linear_velocity: Vec3::ZERO,
        angular_velocity: Vec3::ZERO,
    }]));
    let empty_scene = export_scene(&World::new()).unwrap();

    load_scene_into_world(&mut world, &empty_scene).unwrap();

    assert!(world.query::<InterpolatedPose2D>().is_empty());
    assert!(world.query::<PhysicsTeleport2D>().is_empty());
    assert!(world.get_resource::<BodyImpulses3D>().is_none());
    assert!(world.get_resource::<BodyPoses3D>().is_none());
    assert!(
        world.get_resource::<BodyImpulses2D>().is_none(),
        "2D impulses"
    );
    assert!(world.get_resource::<BodyPoses2D>().is_none(), "2D poses");
}
