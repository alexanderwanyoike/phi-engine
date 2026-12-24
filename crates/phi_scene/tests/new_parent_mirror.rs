//! An entity that gets a new parent and keeps its world transform also keeps its mirrors on the
//! same axes and its angle. The new local signs are the world signs of the entity times the world
//! signs of the new parent, as in the physics chains.

use glam::{Affine2, Mat3};
use phi_core::{Entity, Quat, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_scene::{set_parent, world_transform_2d, world_transform_3d, KeepTransform};

const EPSILON: f32 = 1e-5;

fn spawn_with<T: 'static>(world: &mut World, transform: T) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    entity
}

/// The parents before and after the link, as transforms of a root.
struct Case2D {
    child: Transform2D,
    old_parent: Option<Transform2D>,
    new_parent: Option<Transform2D>,
    scale: Vec2,
    rotation: f32,
}

fn check_2d(case: Case2D) {
    let mut world = World::new();
    let child = spawn_with(&mut world, case.child);
    if let Some(old_parent) = case.old_parent {
        let old_parent = spawn_with(&mut world, old_parent);
        set_parent(&mut world, child, Some(old_parent), KeepTransform::Local).unwrap();
    }
    let new_parent = case.new_parent.map(|parent| spawn_with(&mut world, parent));
    let before: Affine2 = world_transform_2d(&world, child).unwrap().affine;

    set_parent(&mut world, child, new_parent, KeepTransform::World).unwrap();

    let after = world_transform_2d(&world, child).unwrap().affine;
    assert!(
        after.abs_diff_eq(before, EPSILON),
        "the world transform changed"
    );
    let local = world.get_component::<Transform2D>(child).unwrap();
    assert!(
        local.scale.abs_diff_eq(case.scale, EPSILON),
        "the mirror moved to another axis: {local:?}"
    );
    assert!(
        (local.rotation - case.rotation).abs() < EPSILON,
        "the angle is not {}: {local:?}",
        case.rotation
    );
}

fn turned(angle: f32, scale: (f32, f32)) -> Transform2D {
    Transform2D::from_xy(2.0, 1.0)
        .with_rotation(angle)
        .with_scale(scale.0, scale.1)
}

#[test]
fn a_2d_entity_with_a_mirror_on_y_keeps_its_mirror_and_its_angle_under_a_new_parent() {
    check_2d(Case2D {
        child: turned(0.3, (1.0, -1.0)),
        old_parent: None,
        new_parent: Some(turned(0.5, (1.0, 1.0))),
        scale: Vec2::new(1.0, -1.0),
        rotation: 0.3 - 0.5,
    });
}

#[test]
fn a_2d_entity_under_a_new_parent_with_a_mirror_on_y_gets_the_mirror_on_y() {
    // The parent mirror turns the angle below it to the other side, so 0.5 - 0.2 is 0.3.
    check_2d(Case2D {
        child: turned(0.3, (1.0, 1.0)),
        old_parent: None,
        new_parent: Some(turned(0.5, (1.0, -1.0))),
        scale: Vec2::new(1.0, -1.0),
        rotation: 0.2,
    });
}

#[test]
fn a_2d_entity_under_a_new_parent_with_a_mirror_on_x_gets_the_mirror_on_x() {
    check_2d(Case2D {
        child: turned(0.3, (1.0, 1.0)),
        old_parent: None,
        new_parent: Some(turned(0.5, (-1.0, 1.0))),
        scale: Vec2::new(-1.0, 1.0),
        rotation: 0.2,
    });
}

#[test]
fn a_2d_entity_that_leaves_a_parent_with_a_mirror_on_y_keeps_the_mirror_on_y() {
    // The world angle is 0.5 - 0.3, because the old parent mirror turns the child angle.
    check_2d(Case2D {
        child: turned(0.3, (1.0, 1.0)),
        old_parent: Some(turned(0.5, (1.0, -1.0))),
        new_parent: None,
        scale: Vec2::new(1.0, -1.0),
        rotation: 0.2,
    });
}

#[test]
fn a_2d_entity_with_mirrors_on_both_axes_keeps_them_and_its_angle() {
    check_2d(Case2D {
        child: turned(0.3, (-1.0, -1.0)),
        old_parent: None,
        new_parent: Some(turned(0.5, (1.0, 1.0))),
        scale: Vec2::new(-1.0, -1.0),
        rotation: 0.3 - 0.5,
    });
}

/// `parent_scale` has only signs. The local rotation is the parent mirror around the relative
/// rotation, so that the mirrored local rotation under the parent gives the world rotation.
fn check_3d(scale: Vec3, parent_scale: Vec3) {
    let mut world = World::new();
    let parent_rotation = Quat::from_rotation_z(0.5) * Quat::from_rotation_x(0.2);
    let parent = spawn_with(
        &mut world,
        Transform3D {
            position: Vec3::new(2.0, 1.0, 0.0),
            rotation: parent_rotation,
            scale: parent_scale,
        },
    );
    let rotation = Quat::from_rotation_z(0.3) * Quat::from_rotation_y(-0.4);
    let child = spawn_with(
        &mut world,
        Transform3D {
            position: Vec3::new(3.0, 0.0, 1.0),
            rotation,
            scale,
        },
    );
    let before = world_transform_3d(&world, child).unwrap().0;

    set_parent(&mut world, child, Some(parent), KeepTransform::World).unwrap();

    let after = world_transform_3d(&world, child).unwrap().0;
    assert!(
        after.abs_diff_eq(before, EPSILON),
        "the world transform changed"
    );
    let local = *world.get_component::<Transform3D>(child).unwrap();
    assert!(
        local.scale.abs_diff_eq(scale * parent_scale, EPSILON),
        "the mirror moved to another axis: {local:?}"
    );
    let mirror = Mat3::from_diagonal(parent_scale);
    let relative = Mat3::from_quat(parent_rotation.inverse() * rotation);
    let expected = Quat::from_mat3(&(mirror * relative * mirror));
    assert!(
        local.rotation.angle_between(expected) < EPSILON,
        "the rotation changed: {local:?}"
    );
}

#[test]
fn a_3d_entity_with_a_mirror_on_y_keeps_its_mirror_and_its_rotation_under_a_new_parent() {
    check_3d(Vec3::new(1.0, -1.0, 1.0), Vec3::ONE);
}

#[test]
fn a_3d_entity_with_a_mirror_on_z_keeps_its_mirror_and_its_rotation_under_a_new_parent() {
    check_3d(Vec3::new(1.0, 1.0, -1.0), Vec3::ONE);
}

#[test]
fn a_3d_entity_with_mirrors_on_x_and_y_keeps_them_and_its_rotation_under_a_new_parent() {
    check_3d(Vec3::new(-1.0, -1.0, 1.0), Vec3::ONE);
}

#[test]
fn a_3d_entity_under_a_new_parent_with_a_mirror_on_y_gets_the_mirror_on_y() {
    check_3d(Vec3::ONE, Vec3::new(1.0, -1.0, 1.0));
}

#[test]
fn a_2d_entity_under_a_new_parent_whose_parent_has_a_mirror_on_y_gets_the_mirror_on_y() {
    let mut world = World::new();
    let grandparent = spawn_with(&mut world, turned(0.4, (1.0, -1.0)));
    let parent = spawn_with(&mut world, turned(0.1, (1.0, 1.0)));
    set_parent(&mut world, parent, Some(grandparent), KeepTransform::Local).unwrap();
    let child = spawn_with(&mut world, turned(0.3, (1.0, 1.0)));
    let before = world_transform_2d(&world, child).unwrap().affine;

    set_parent(&mut world, child, Some(parent), KeepTransform::World).unwrap();

    let after = world_transform_2d(&world, child).unwrap().affine;
    assert!(
        after.abs_diff_eq(before, EPSILON),
        "the world transform changed"
    );
    let local = world.get_component::<Transform2D>(child).unwrap();
    assert!(
        local.scale.abs_diff_eq(Vec2::new(1.0, -1.0), EPSILON),
        "the mirror moved to another axis: {local:?}"
    );
    // The world angle of the parent is 0.4 - 0.1 under the mirror of the grandparent. The child
    // angle below that mirror turns too, so 0.3 = 0.3 - local, and the local angle is 0.
    assert!(
        local.rotation.abs() < EPSILON,
        "the angle is not 0: {local:?}"
    );
}
