use glam::Affine3A;
use phi_core::{Entity, Transform3D, World};
use phi_scene::{
    propagate_transforms, render_world_transform_3d, set_parent, world_transform_3d, Body,
    BodyKind, GlobalTransform3D, InterpolatedPose3D, KeepTransform, PhysicsInterpolationEnabled,
};

fn spawn_with(world: &mut World, local: Transform3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, local);
    entity
}

fn attach(world: &mut World, child: Entity, parent: Entity) {
    set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
}

fn global_3d(world: &World, entity: Entity) -> Affine3A {
    world.get_component::<GlobalTransform3D>(entity).unwrap().0
}

#[test]
fn a_nested_interpolated_body_moves_its_mesh_child_with_its_local_history() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform3D::from_xyz(10.0, 0.0, 0.0));
    let current = Transform3D::from_xyz(8.0, 0.0, 0.0);
    let body = spawn_with(&mut world, current);
    let mesh = spawn_with(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
    attach(&mut world, body, parent);
    attach(&mut world, mesh, body);
    world.insert_component(
        body,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    let mut pose = InterpolatedPose3D::new(Transform3D::from_xyz(3.0, 0.0, 0.0));
    pose.advance(current, true);
    world.insert_component(body, pose);

    propagate_transforms(&mut world);

    assert_eq!(global_3d(&world, mesh).translation.x, 15.0);
    assert_eq!(
        render_world_transform_3d(&world, mesh)
            .unwrap()
            .0
            .translation
            .x,
        15.0
    );
    assert_eq!(
        world_transform_3d(&world, mesh).unwrap().0.translation.x,
        20.0
    );

    world.insert_resource(PhysicsInterpolationEnabled(false));
    propagate_transforms(&mut world);
    assert_eq!(global_3d(&world, mesh).translation.x, 20.0);
    assert_eq!(
        render_world_transform_3d(&world, mesh)
            .unwrap()
            .0
            .translation
            .x,
        20.0
    );

    world.insert_resource(PhysicsInterpolationEnabled(true));
    world.get_component_mut::<Body>(body).unwrap().kind = BodyKind::Static;
    propagate_transforms(&mut world);
    assert_eq!(global_3d(&world, mesh).translation.x, 20.0);
    world.get_component_mut::<Body>(body).unwrap().kind = BodyKind::Dynamic;

    let new_parent = spawn_with(&mut world, Transform3D::from_xyz(50.0, 0.0, 0.0));
    attach(&mut world, body, new_parent);
    propagate_transforms(&mut world);
    assert_eq!(global_3d(&world, mesh).translation.x, 60.0);
}
