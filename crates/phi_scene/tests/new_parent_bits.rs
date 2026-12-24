//! A new parent that keeps the world transform gives the local transform of glam's
//! decomposition, bit for bit, when no axis but x has a mirror. A skew gives the nearest
//! transform.

use glam::Affine2;
use phi_core::{Entity, Quat, Transform2D, Transform3D, Vec3, World};
use phi_scene::{set_parent, world_transform_2d, world_transform_3d, KeepTransform};

fn spawn_with<T: 'static>(world: &mut World, transform: T) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    entity
}

/// The parent has a non-uniform scale and the child turns under it, so the child's new local
/// matrix has a skew.
fn check_2d(child_scale: (f32, f32)) {
    let mut world = World::new();
    let parent = spawn_with(
        &mut world,
        Transform2D::from_xy(2.0, 1.0)
            .with_rotation(0.7)
            .with_scale(2.0, 0.5),
    );
    let child = spawn_with(
        &mut world,
        Transform2D::from_xy(-1.0, 3.0)
            .with_rotation(0.3)
            .with_scale(child_scale.0, child_scale.1),
    );
    let parent_world: Affine2 = world_transform_2d(&world, parent).unwrap().affine;
    let child_world = world_transform_2d(&world, child).unwrap().affine;
    let (scale, angle, position) =
        (parent_world.inverse() * child_world).to_scale_angle_translation();

    set_parent(&mut world, child, Some(parent), KeepTransform::World).unwrap();

    let local = world.get_component::<Transform2D>(child).unwrap();
    assert_eq!(
        local.scale.to_array().map(f32::to_bits),
        scale.to_array().map(f32::to_bits)
    );
    assert_eq!(local.rotation.to_bits(), angle.to_bits());
    assert_eq!(
        local.position.to_array().map(f32::to_bits),
        position.to_array().map(f32::to_bits)
    );
}

fn check_3d(child_scale: Vec3) {
    let mut world = World::new();
    let parent = spawn_with(
        &mut world,
        Transform3D {
            position: Vec3::new(2.0, 1.0, -1.0),
            rotation: Quat::from_euler(glam::EulerRot::YXZ, 0.7, 0.2, -0.4),
            scale: Vec3::new(2.0, 0.5, 1.5),
        },
    );
    let child = spawn_with(
        &mut world,
        Transform3D {
            position: Vec3::new(-1.0, 3.0, 0.5),
            rotation: Quat::from_euler(glam::EulerRot::YXZ, -0.3, 0.6, 0.1),
            scale: child_scale,
        },
    );
    let parent_world = world_transform_3d(&world, parent).unwrap().0;
    let child_world = world_transform_3d(&world, child).unwrap().0;
    let (scale, rotation, position) =
        (parent_world.inverse() * child_world).to_scale_rotation_translation();

    set_parent(&mut world, child, Some(parent), KeepTransform::World).unwrap();

    let local = world.get_component::<Transform3D>(child).unwrap();
    assert_eq!(
        local.scale.to_array().map(f32::to_bits),
        scale.to_array().map(f32::to_bits)
    );
    assert_eq!(
        local.rotation.to_array().map(f32::to_bits),
        rotation.normalize().to_array().map(f32::to_bits)
    );
    assert_eq!(
        local.position.to_array().map(f32::to_bits),
        position.to_array().map(f32::to_bits)
    );
}

#[test]
fn a_2d_entity_with_no_mirror_gets_the_bits_of_the_glam_decomposition() {
    check_2d((1.5, 3.0));
}

#[test]
fn a_2d_entity_with_a_mirror_on_x_gets_the_bits_of_the_glam_decomposition() {
    check_2d((-1.5, 3.0));
}

#[test]
fn a_3d_entity_with_no_mirror_gets_the_bits_of_the_glam_decomposition() {
    check_3d(Vec3::new(1.5, 3.0, 0.8));
}

#[test]
fn a_3d_entity_with_a_mirror_on_x_gets_the_bits_of_the_glam_decomposition() {
    check_3d(Vec3::new(-1.5, 3.0, 0.8));
}
