use phi_core::{Transform3D, Vec3, World};
use phi_scene::Collider3D;

use crate::{PhysicsWorld3D, QueryOptions3D, RayQuery3D};

#[test]
fn a_world_without_project_settings_uses_default_layer_names() {
    let mut world = World::new();
    let wall = world.spawn();
    world.insert_component(wall, Transform3D::from_xyz(2.0, 0.0, 0.0));
    world.insert_component(wall, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let query = RayQuery3D {
        from: Vec3::ZERO,
        direction: Vec3::X,
        max_distance: 10.0,
        options: QueryOptions3D {
            mask: Some(vec!["default".to_owned()]),
            ..Default::default()
        },
    };
    assert_eq!(
        physics
            .intersect_ray("test", &query)
            .unwrap()
            .unwrap()
            .entity,
        wall
    );
}

fn ray_at_height(y: f32) -> RayQuery3D {
    RayQuery3D {
        from: Vec3::Y * y,
        direction: Vec3::X,
        max_distance: 5.0,
        options: QueryOptions3D::default(),
    }
}

#[test]
fn queries_reuse_the_tree_until_a_collider_moves_or_leaves() {
    let mut world = World::new();
    let wall = world.spawn();
    world.insert_component(wall, Transform3D::from_xyz(2.0, 0.0, 0.0));
    world.insert_component(wall, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    let mut ray = ray_at_height(0.0);
    physics.prepare_queries(&world);
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        wall
    );
    physics.prepare_step(&mut world);
    physics.step(&mut world);
    physics.prepare_queries(&world);
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        wall
    );
    assert_eq!(physics.query_builds, 1);

    world.insert_component(wall, Transform3D::from_xyz(2.0, 8.0, 0.0));
    physics.prepare_queries(&world);
    assert_eq!(physics.intersect_ray("test", &ray).unwrap(), None);
    ray.from.y = 8.0;
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        wall
    );
    assert_eq!(physics.query_builds, 2);

    world.remove_component::<Collider3D>(wall);
    physics.prepare_queries(&world);
    assert_eq!(physics.intersect_ray("test", &ray).unwrap(), None);
    assert_eq!(physics.query_builds, 3);
}

#[test]
fn a_query_between_fixed_and_script_sync_cannot_cache_the_old_pose() {
    let mut world = World::new();
    let wall = world.spawn();
    world.insert_component(wall, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    world.insert_component(wall, Transform3D::from_xyz(2.0, 8.0, 0.0));
    physics.prepare_step(&mut world);
    let ray = ray_at_height(8.0);
    let _ = physics.intersect_ray("test", &ray).unwrap();
    physics.prepare_queries(&world);
    assert_eq!(
        physics
            .intersect_ray("test", &ray)
            .unwrap()
            .map(|hit| hit.entity),
        Some(wall)
    );
}

#[test]
fn the_cached_tree_follows_a_dynamic_body_and_its_child_collider() {
    use phi_scene::{set_parent, Body, BodyKind, KeepTransform};
    let mut world = World::new();
    let parent = world.spawn();
    world.insert_component(parent, Transform3D::from_xyz(2.0, 0.0, 0.0));
    world.insert_component(
        parent,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    let child = world.spawn();
    world.insert_component(child, Transform3D::default());
    world.insert_component(child, Collider3D::default());
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    let mut physics = PhysicsWorld3D::default();
    let mut ray = ray_at_height(0.0);
    physics.prepare_queries(&world);
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        child
    );
    for _ in 0..60 {
        physics.step(&mut world);
    }
    physics.prepare_queries(&world);
    assert_eq!(physics.intersect_ray("test", &ray).unwrap(), None);
    ray.from.y = physics.body(parent).unwrap().translation().y;
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        child
    );
    world.insert_component(child, Transform3D::from_xyz(0.0, 3.0, 0.0));
    physics.prepare_queries(&world);
    ray.from.y += 3.0;
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        child
    );
    assert_eq!(physics.query_builds, 3);
}
