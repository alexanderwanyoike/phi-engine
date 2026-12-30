//! Tests the world transform of each entity, which is its parent's world transform times its
//! own transform.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use glam::{Affine2, Affine3A, Vec2, Vec3};
use phi_core::{App, Entity, Quat, Stage, Transform2D, Transform3D, World};
use phi_scene::{
    invertible_parent_transform_2d, propagate_transforms, set_parent, world_transform_2d,
    world_transform_3d, ChildOf, Children, GlobalTransform2D, GlobalTransform3D, HierarchyError,
    KeepTransform, ScenePlugin,
};

const EPSILON: f32 = 1e-5;

fn spawn_with<T: 'static>(world: &mut World, transform: T) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    entity
}

fn attach(world: &mut World, child: Entity, parent: Entity) {
    set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
}

fn parent_of(world: &World, child: Entity) -> Option<Entity> {
    world.get_component::<ChildOf>(child).map(ChildOf::parent)
}

fn children_of(world: &World, parent: Entity) -> Vec<Entity> {
    world
        .get_component::<Children>(parent)
        .map(|children| children.as_slice().to_vec())
        .unwrap_or_default()
}

fn global_3d(world: &World, entity: Entity) -> Affine3A {
    world.get_component::<GlobalTransform3D>(entity).unwrap().0
}

fn global_2d(world: &World, entity: Entity) -> GlobalTransform2D {
    *world.get_component::<GlobalTransform2D>(entity).unwrap()
}

fn world_3d_now(world: &World, entity: Entity) -> Affine3A {
    world_transform_3d(world, entity).unwrap().0
}

/// A parent at (1, 2, 3), rotated 90 degrees about z, with the scale (2, 1, 1).
fn rotated_scaled_parent_3d() -> Transform3D {
    Transform3D::from_xyz(1.0, 2.0, 3.0)
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
        .with_scale(Vec3::new(2.0, 1.0, 1.0))
}

/// A child at (1, 0, 0), rotated 90 degrees about z, with the scale (1, 3, 1).
fn rotated_scaled_child_3d() -> Transform3D {
    Transform3D::from_xyz(1.0, 0.0, 0.0)
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
        .with_scale(Vec3::new(1.0, 3.0, 1.0))
}

fn rotated_scaled_parent_2d() -> Transform2D {
    Transform2D::from_xy(1.0, 2.0)
        .with_rotation(FRAC_PI_2)
        .with_scale(2.0, 1.0)
        .with_z(1.0)
}

fn rotated_scaled_child_2d() -> Transform2D {
    Transform2D::from_xy(1.0, 0.0)
        .with_rotation(FRAC_PI_2)
        .with_scale(1.0, 3.0)
        .with_z(0.5)
}

#[test]
fn a_3d_child_follows_the_rotation_and_the_non_uniform_scale_of_its_parent() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, rotated_scaled_parent_3d());
    let child = spawn_with(&mut world, rotated_scaled_child_3d());
    attach(&mut world, child, parent);

    propagate_transforms(&mut world);

    // The parent scales the child's offset on its x axis to 2, then rotates it onto y. The child's
    // y axis (length 3) rotates onto the parent's x axis, which the parent scales by 2.
    let expected = Affine3A::from_cols(
        Vec3::new(-1.0, 0.0, 0.0).into(),
        Vec3::new(0.0, -6.0, 0.0).into(),
        Vec3::Z.into(),
        Vec3::new(1.0, 4.0, 3.0).into(),
    );
    assert!(global_3d(&world, child).abs_diff_eq(expected, EPSILON));
    assert_eq!(
        global_3d(&world, parent),
        Affine3A::from_scale_rotation_translation(
            Vec3::new(2.0, 1.0, 1.0),
            Quat::from_rotation_z(FRAC_PI_2),
            Vec3::new(1.0, 2.0, 3.0),
        )
    );
}

#[test]
fn a_2d_child_finds_the_transform_of_its_parent_and_the_parent_that_has_no_inverse() {
    let mut world = World::new();
    let [root, plain] = [world.spawn(), world.spawn()];
    let child = spawn_with(&mut world, Transform2D::default());
    assert!(invertible_parent_transform_2d(&world, child)
        .unwrap()
        .is_none());
    attach(&mut world, child, plain);
    assert!(
        invertible_parent_transform_2d(&world, child)
            .unwrap()
            .is_none(),
        "the parent has no 2D transform"
    );

    let parent = spawn_with(&mut world, rotated_scaled_parent_2d());
    world.insert_component(root, Transform2D::from_xy(3.0, 0.0));
    attach(&mut world, parent, root);
    attach(&mut world, child, parent);
    let (found, global) = invertible_parent_transform_2d(&world, child)
        .unwrap()
        .unwrap();
    assert_eq!(found, parent);
    assert_eq!(Some(global), world_transform_2d(&world, parent));

    world
        .get_component_mut::<Transform2D>(root)
        .unwrap()
        .scale
        .x = 0.0;
    let error = invertible_parent_transform_2d(&world, child).unwrap_err();
    assert_eq!(error.parent, parent);
}

#[test]
fn a_2d_child_follows_the_rotation_and_the_non_uniform_scale_of_its_parent() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, rotated_scaled_parent_2d());
    let child = spawn_with(&mut world, rotated_scaled_child_2d());
    attach(&mut world, child, parent);

    propagate_transforms(&mut world);

    let expected = Affine2::from_cols(
        Vec2::new(-1.0, 0.0),
        Vec2::new(0.0, -6.0),
        Vec2::new(1.0, 4.0),
    );
    assert!(global_2d(&world, child)
        .affine
        .abs_diff_eq(expected, EPSILON));
}

#[test]
fn the_world_z_is_the_sum_of_the_z_values_from_the_root() {
    let mut world = World::new();
    let root = spawn_with(&mut world, Transform2D::default().with_z(1.0));
    let child = spawn_with(&mut world, Transform2D::default().with_z(0.5));
    let grandchild = spawn_with(&mut world, Transform2D::default().with_z(-2.0));
    attach(&mut world, child, root);
    attach(&mut world, grandchild, child);

    propagate_transforms(&mut world);

    assert_eq!(global_2d(&world, root).z, 1.0);
    assert_eq!(global_2d(&world, child).z, 1.5);
    assert_eq!(global_2d(&world, grandchild).z, -0.5);
}

#[test]
fn the_chain_stops_at_a_parent_without_a_transform_of_the_same_kind() {
    let mut world = World::new();
    let root_3d = spawn_with(&mut world, Transform3D::from_xyz(10.0, 0.0, 0.0));
    let group = world.spawn();
    let child_3d = spawn_with(&mut world, Transform3D::from_xyz(1.0, 0.0, 0.0));
    let child_2d = spawn_with(&mut world, Transform2D::from_xy(2.0, 0.0));
    attach(&mut world, group, root_3d);
    attach(&mut world, child_3d, group);
    attach(&mut world, child_2d, root_3d);

    propagate_transforms(&mut world);

    assert_eq!(
        global_3d(&world, child_3d).translation,
        Vec3::new(1.0, 0.0, 0.0).into()
    );
    assert_eq!(
        global_2d(&world, child_2d).affine.translation,
        Vec2::new(2.0, 0.0)
    );
    assert!(world.get_component::<GlobalTransform3D>(group).is_none());
    assert!(world.get_component::<GlobalTransform2D>(root_3d).is_none());
}

#[test]
fn the_chain_stops_at_a_parent_that_is_not_alive() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform3D::from_xyz(10.0, 0.0, 0.0));
    let child = spawn_with(&mut world, Transform3D::from_xyz(1.0, 0.0, 0.0));
    attach(&mut world, child, parent);
    world.despawn(parent);

    propagate_transforms(&mut world);

    assert_eq!(
        global_3d(&world, child).translation,
        Vec3::new(1.0, 0.0, 0.0).into()
    );
    assert_eq!(world_3d_now(&world, child), global_3d(&world, child));
}

#[test]
fn the_helpers_give_the_same_bits_as_propagation() {
    let mut world = World::new();
    let root_3d = spawn_with(&mut world, rotated_scaled_parent_3d());
    let child_3d = spawn_with(&mut world, rotated_scaled_child_3d());
    let grandchild_3d = spawn_with(
        &mut world,
        Transform3D::from_xyz(0.3, -0.7, 2.0).with_rotation(Quat::from_rotation_x(0.4)),
    );
    attach(&mut world, child_3d, root_3d);
    attach(&mut world, grandchild_3d, child_3d);
    let root_2d = spawn_with(&mut world, rotated_scaled_parent_2d());
    let child_2d = spawn_with(&mut world, rotated_scaled_child_2d());
    let grandchild_2d = spawn_with(
        &mut world,
        Transform2D::from_xy(0.3, -0.7).with_rotation(0.4),
    );
    attach(&mut world, child_2d, root_2d);
    attach(&mut world, grandchild_2d, child_2d);

    propagate_transforms(&mut world);

    for entity in [root_3d, child_3d, grandchild_3d] {
        assert_eq!(
            world_transform_3d(&world, entity),
            world.get_component::<GlobalTransform3D>(entity).copied()
        );
    }
    for entity in [root_2d, child_2d, grandchild_2d] {
        assert_eq!(
            world_transform_2d(&world, entity),
            world.get_component::<GlobalTransform2D>(entity).copied()
        );
    }
}

#[test]
fn the_helpers_see_a_change_after_the_last_propagation() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform3D::default());
    let child = spawn_with(&mut world, Transform3D::from_xyz(1.0, 0.0, 0.0));
    attach(&mut world, child, parent);
    propagate_transforms(&mut world);

    world
        .get_component_mut::<Transform3D>(parent)
        .unwrap()
        .position = Vec3::new(0.0, 5.0, 0.0);

    assert_eq!(
        world_3d_now(&world, child).translation,
        Vec3::new(1.0, 5.0, 0.0).into()
    );
    assert_eq!(
        global_3d(&world, child).translation,
        Vec3::new(1.0, 0.0, 0.0).into()
    );
}

#[test]
fn an_entity_without_a_transform_has_no_world_transform_now() {
    let mut world = World::new();
    let entity = world.spawn();

    assert_eq!(world_transform_3d(&world, entity), None);
    assert_eq!(world_transform_2d(&world, entity), None);
}

#[test]
fn the_scene_plugin_propagates_after_the_update_stage() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let parent = spawn_with(&mut app.world, Transform3D::default());
    let child = spawn_with(&mut app.world, Transform3D::from_xyz(1.0, 0.0, 0.0));
    attach(&mut app.world, child, parent);
    app.add_system(Stage::Update, move |world| {
        world
            .get_component_mut::<Transform3D>(parent)
            .unwrap()
            .position
            .y += 1.0;
    });

    app.tick(1.0 / 60.0);

    assert_eq!(
        global_3d(&app.world, child).translation,
        Vec3::new(1.0, 1.0, 0.0).into()
    );
}

#[test]
fn a_3d_reparent_that_keeps_the_world_transform_changes_the_local_transform() {
    let mut world = World::new();
    let old_parent = spawn_with(
        &mut world,
        Transform3D::from_xyz(5.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_y(0.6))
            .with_uniform_scale(1.5),
    );
    let new_parent = spawn_with(
        &mut world,
        Transform3D::from_xyz(1.0, 2.0, 3.0)
            .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
            .with_uniform_scale(2.0),
    );
    let child = spawn_with(
        &mut world,
        Transform3D::from_xyz(0.5, -1.0, 2.0)
            .with_rotation(Quat::from_rotation_x(0.3))
            .with_scale(Vec3::new(1.0, 3.0, 1.0)),
    );
    attach(&mut world, child, old_parent);
    let before = world_3d_now(&world, child);

    set_parent(&mut world, child, Some(new_parent), KeepTransform::World).unwrap();
    propagate_transforms(&mut world);

    assert!(global_3d(&world, child).abs_diff_eq(before, EPSILON));
    let local = world.get_component::<Transform3D>(child).unwrap();
    assert!(local
        .scale
        .abs_diff_eq(Vec3::new(0.75, 2.25, 0.75), EPSILON));
}

#[test]
fn a_2d_reparent_that_keeps_the_world_transform_changes_the_local_transform() {
    let mut world = World::new();
    let old_parent = spawn_with(
        &mut world,
        Transform2D::from_xy(5.0, 0.0)
            .with_rotation(0.6)
            .with_scale(1.5, 1.5)
            .with_z(1.0),
    );
    let new_parent = spawn_with(
        &mut world,
        Transform2D::from_xy(1.0, 2.0)
            .with_rotation(FRAC_PI_2)
            .with_scale(2.0, 2.0)
            .with_z(-1.0),
    );
    let child = spawn_with(
        &mut world,
        Transform2D::from_xy(0.5, -1.0)
            .with_rotation(0.3)
            .with_scale(1.0, 3.0)
            .with_z(2.0),
    );
    attach(&mut world, child, old_parent);
    let before = world_transform_2d(&world, child).unwrap();

    set_parent(&mut world, child, Some(new_parent), KeepTransform::World).unwrap();
    propagate_transforms(&mut world);

    let after = global_2d(&world, child);
    assert!(after.affine.abs_diff_eq(before.affine, EPSILON));
    assert_eq!(after.z, 3.0);
    assert_eq!(world.get_component::<Transform2D>(child).unwrap().z, 4.0);
}

#[test]
fn a_child_that_becomes_a_root_and_keeps_its_world_transform_gets_it_as_its_local_transform() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, rotated_scaled_parent_3d());
    let child = spawn_with(&mut world, Transform3D::from_xyz(1.0, 0.0, 0.0));
    attach(&mut world, child, parent);
    let before = world_3d_now(&world, child);

    set_parent(&mut world, child, None, KeepTransform::World).unwrap();

    let local = world.get_component::<Transform3D>(child).unwrap();
    assert!(local
        .position
        .abs_diff_eq(Vec3::new(1.0, 4.0, 3.0), EPSILON));
    assert!(world_3d_now(&world, child).abs_diff_eq(before, EPSILON));
}

#[test]
fn a_reparent_under_a_parent_without_a_transform_keeps_the_world_transform() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, rotated_scaled_parent_2d());
    let group = world.spawn();
    let child = spawn_with(&mut world, Transform2D::from_xy(1.0, 0.0).with_z(0.5));
    attach(&mut world, child, parent);
    let before = world_transform_2d(&world, child).unwrap();

    set_parent(&mut world, child, Some(group), KeepTransform::World).unwrap();

    let after = world_transform_2d(&world, child).unwrap();
    assert!(after.affine.abs_diff_eq(before.affine, EPSILON));
    assert_eq!(after.z, 1.5);
}

#[test]
fn a_3d_reparent_that_keeps_the_world_transform_refuses_a_parent_with_a_zero_scale() {
    let mut world = World::new();
    let flat_parent = spawn_with(
        &mut world,
        Transform3D::default().with_scale(Vec3::new(0.0, 1.0, 1.0)),
    );
    let old_parent = spawn_with(&mut world, Transform3D::default());
    let local = Transform3D::from_xyz(1.0, 2.0, 3.0);
    let child = spawn_with(&mut world, local);
    attach(&mut world, child, old_parent);

    let error = set_parent(&mut world, child, Some(flat_parent), KeepTransform::World).unwrap_err();

    assert!(matches!(error, HierarchyError::SingularTransform(id) if id == child.to_u64()));
    assert_eq!(parent_of(&world, child), Some(old_parent));
    assert_eq!(children_of(&world, old_parent), [child]);
    assert!(children_of(&world, flat_parent).is_empty());
    assert_eq!(world.get_component::<Transform3D>(child), Some(&local));
}

#[test]
fn a_3d_child_with_a_zero_scale_cannot_keep_its_world_transform_as_a_root() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform3D::from_xyz(5.0, 0.0, 0.0));
    let local = Transform3D::default().with_uniform_scale(0.0);
    let child = spawn_with(&mut world, local);
    attach(&mut world, child, parent);

    let error = set_parent(&mut world, child, None, KeepTransform::World).unwrap_err();

    assert!(matches!(error, HierarchyError::SingularTransform(id) if id == child.to_u64()));
    assert_eq!(parent_of(&world, child), Some(parent));
    assert_eq!(children_of(&world, parent), [child]);
    assert_eq!(world.get_component::<Transform3D>(child), Some(&local));
}

#[test]
fn a_2d_reparent_that_keeps_the_world_transform_refuses_a_parent_with_a_zero_scale() {
    let mut world = World::new();
    let flat_parent = spawn_with(&mut world, Transform2D::default().with_scale(0.0, 1.0));
    let old_parent = spawn_with(&mut world, Transform2D::default());
    let local = Transform2D::from_xy(1.0, 2.0);
    let child = spawn_with(&mut world, local);
    attach(&mut world, child, old_parent);

    let error = set_parent(&mut world, child, Some(flat_parent), KeepTransform::World).unwrap_err();

    assert!(matches!(error, HierarchyError::SingularTransform(id) if id == child.to_u64()));
    assert_eq!(parent_of(&world, child), Some(old_parent));
    assert_eq!(children_of(&world, old_parent), [child]);
    assert!(children_of(&world, flat_parent).is_empty());
    assert_eq!(world.get_component::<Transform2D>(child), Some(&local));
}

#[test]
fn a_2d_child_with_a_zero_scale_cannot_keep_its_world_transform_as_a_root() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform2D::from_xy(5.0, 0.0));
    let local = Transform2D::default()
        .with_rotation(0.5)
        .with_scale(1.0, 0.0);
    let child = spawn_with(&mut world, local);
    attach(&mut world, child, parent);

    let error = set_parent(&mut world, child, None, KeepTransform::World).unwrap_err();

    assert!(matches!(error, HierarchyError::SingularTransform(id) if id == child.to_u64()));
    assert_eq!(parent_of(&world, child), Some(parent));
    assert_eq!(children_of(&world, parent), [child]);
    assert_eq!(world.get_component::<Transform2D>(child), Some(&local));
}

#[test]
fn a_reparent_under_a_parent_with_a_non_uniform_scale_keeps_a_unit_rotation() {
    let mut world = World::new();
    let stretched_parent = spawn_with(
        &mut world,
        Transform3D::default().with_scale(Vec3::new(2.0, 1.0, 1.0)),
    );
    let child = spawn_with(
        &mut world,
        Transform3D::default().with_rotation(Quat::from_rotation_z(FRAC_PI_4)),
    );

    set_parent(
        &mut world,
        child,
        Some(stretched_parent),
        KeepTransform::World,
    )
    .unwrap();

    let rotation = world.get_component::<Transform3D>(child).unwrap().rotation;
    assert!((rotation.length() - 1.0).abs() < EPSILON);
}

#[test]
fn a_singular_2d_parent_leaves_both_local_transforms_of_a_2d_and_3d_child() {
    let mut world = World::new();
    let flat_parent = spawn_with(&mut world, Transform2D::default().with_scale(0.0, 1.0));
    world.insert_component(flat_parent, Transform3D::from_xyz(5.0, 0.0, 0.0));
    let local_3d = Transform3D::from_xyz(1.0, 2.0, 3.0);
    let local_2d = Transform2D::from_xy(4.0, 5.0);
    let child = spawn_with(&mut world, local_3d);
    world.insert_component(child, local_2d);

    let error = set_parent(&mut world, child, Some(flat_parent), KeepTransform::World).unwrap_err();

    assert!(matches!(error, HierarchyError::SingularTransform(id) if id == child.to_u64()));
    assert_eq!(parent_of(&world, child), None);
    assert!(children_of(&world, flat_parent).is_empty());
    assert_eq!(world.get_component::<Transform3D>(child), Some(&local_3d));
    assert_eq!(world.get_component::<Transform2D>(child), Some(&local_2d));
}
