use phi_core::{Quat, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_scene::{
    set_parent, set_world_position_2d, set_world_position_3d, HierarchyError, KeepTransform,
    TransformKind,
};

#[test]
fn world_position_keeps_the_other_transform_fields_on_roots() {
    let mut world = World::new();
    let root = world.spawn();
    let before2d = Transform2D::from_xy(2.0, 3.0)
        .with_rotation(1.0)
        .with_scale(2.0, 4.0)
        .with_z(7.0);
    let before3d = Transform3D::from_xyz(2.0, 3.0, 4.0)
        .with_rotation(Quat::from_rotation_x(1.0))
        .with_uniform_scale(2.0);
    world.insert_component(root, before2d);
    world.insert_component(root, before3d);

    set_world_position_2d(&mut world, root, Vec2::ONE).unwrap();
    set_world_position_3d(&mut world, root, Vec3::ONE).unwrap();

    assert_eq!(
        world.get_component::<Transform2D>(root).unwrap(),
        &Transform2D {
            position: Vec2::ONE,
            ..before2d
        }
    );
    assert_eq!(
        world.get_component::<Transform3D>(root).unwrap(),
        &Transform3D {
            position: Vec3::ONE,
            ..before3d
        }
    );
}

#[test]
fn a_singular_parent_or_missing_transform_refuses_the_move() {
    let mut world = World::new();
    let parent = world.spawn();
    let child = world.spawn();
    world.insert_component(parent, Transform2D::default().with_scale(1.0, 0.0));
    let child2d = Transform2D::from_xy(2.0, 3.0);
    world.insert_component(child, child2d);
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();

    assert!(matches!(
        set_world_position_2d(&mut world, child, Vec2::ONE),
        Err(HierarchyError::SingularParent { id, kind: TransformKind::TwoD }) if id == parent.to_u64()
    ));
    assert!(matches!(
        set_world_position_3d(&mut world, child, Vec3::ONE),
        Err(HierarchyError::NoTransform { id, kind: TransformKind::ThreeD }) if id == child.to_u64()
    ));
    assert_eq!(world.get_component::<Transform2D>(child), Some(&child2d));
}
