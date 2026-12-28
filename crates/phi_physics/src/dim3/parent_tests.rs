use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    set_parent, world_transform_3d, Body, BodyKind, CharacterBody, Collider3D, ColliderShape3D,
    KeepTransform,
};

use super::dim::rapier_math;
use crate::PhysicsWorld3D;
use crate::{CharacterMove3D, PhysicsSettings, QueryOptions3D, RayQuery3D};

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    world
}

fn spawn(world: &mut World, transform: Transform3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    entity
}

fn attach(world: &mut World, child: Entity, parent: Entity) {
    set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
}

fn world_position(world: &World, entity: Entity) -> Vec3 {
    world_transform_3d(world, entity)
        .unwrap()
        .0
        .translation
        .into()
}

fn body(world: &mut World, entity: Entity, kind: BodyKind) {
    world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
}

#[test]
fn a_static_or_bodyless_child_teleports_with_its_parent() {
    for kind in [None, Some(BodyKind::Static)] {
        let mut world = world();
        let parent = spawn(&mut world, Transform3D::from_xyz(3.0, 0.0, 0.0));
        let child = spawn(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
        world.insert_component(child, Collider3D::default());
        if let Some(kind) = kind {
            body(&mut world, child, kind);
        }
        attach(&mut world, child, parent);
        let mut physics = PhysicsWorld3D::default();
        let ray = RayQuery3D {
            from: Vec3::ZERO,
            direction: Vec3::X,
            max_distance: 20.0,
            options: QueryOptions3D::default(),
        };

        physics.prepare_queries(&world);
        let hit = physics.intersect_ray("test", &ray).unwrap().unwrap();
        assert_eq!(hit.entity, child);
        assert_eq!(hit.point, Vec3::new(4.5, 0.0, 0.0));
        world
            .get_component_mut::<Transform3D>(parent)
            .unwrap()
            .position
            .x = 5.0;
        physics.prepare_queries(&world);
        let hit = physics.intersect_ray("test", &ray).unwrap().unwrap();
        assert_eq!(hit.point, Vec3::new(6.5, 0.0, 0.0));
        let handle = physics.bodies[&child.index].handle;
        assert_eq!(physics.rapier.bodies[handle].linvel().length(), 0.0);
    }
}

#[test]
fn a_kinematic_child_of_a_moving_parent_pushes_a_dynamic_body() {
    let mut world = world();
    let parent = spawn(&mut world, Transform3D::default());
    let platform = spawn(&mut world, Transform3D::default());
    body(&mut world, platform, BodyKind::Kinematic);
    world.insert_component(platform, Collider3D::default());
    attach(&mut world, platform, parent);
    let pushed = spawn(&mut world, Transform3D::from_xyz(1.0, 0.0, 0.0));
    body(&mut world, pushed, BodyKind::Dynamic);
    world.insert_component(pushed, Collider3D::default());

    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);
    for i in 1..=5 {
        physics.prepare_queries(&world);
        world
            .get_component_mut::<Transform3D>(parent)
            .unwrap()
            .position
            .x = i as f32 * 0.2;
        physics.step(&mut world);
    }

    let handle = physics.bodies[&platform.index].handle;
    assert!(physics.rapier.bodies[handle].linvel().x > 0.0);
    assert!(world_position(&world, pushed).x > 1.5);
}

#[test]
fn a_dynamic_child_keeps_its_world_pose_when_a_parent_moves_or_turns() {
    let mut world = world();
    let parent = spawn(&mut world, Transform3D::from_xyz(10.0, 0.0, 0.0));
    let child = spawn(&mut world, Transform3D::from_xyz(2.0, 3.0, 0.0));
    body(&mut world, child, BodyKind::Dynamic);
    attach(&mut world, child, parent);
    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);
    let initial = world_position(&world, child);
    let expected_rotation = world_transform_3d(&world, child).unwrap().0.matrix3;
    world.insert_component(
        parent,
        Transform3D::from_xyz(100.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
    );

    physics.prepare_queries(&world);
    physics.step(&mut world);

    assert!(world_position(&world, child).abs_diff_eq(initial, 1e-4));
    assert!(world_transform_3d(&world, child)
        .unwrap()
        .0
        .matrix3
        .abs_diff_eq(expected_rotation, 1e-5));
    let local = world.get_component_mut::<Transform3D>(child).unwrap();
    local.position.x += 2.0;
    let edited = world_position(&world, child);
    physics.step(&mut world);
    assert!(world_position(&world, child).abs_diff_eq(edited, 1e-4));
}

#[test]
fn a_dynamic_parent_writes_its_new_pose_before_its_dynamic_child() {
    let mut world = world();
    let child = spawn(&mut world, Transform3D::from_xyz(3.0, 0.0, 0.0));
    let parent = spawn(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
    body(&mut world, parent, BodyKind::Dynamic);
    body(&mut world, child, BodyKind::Dynamic);
    attach(&mut world, child, parent);
    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);
    let initial = world_position(&world, child);
    let handle = physics.bodies[&parent.index].handle;
    physics.rapier.bodies[handle].set_linvel(rapier_math::vector(Vec3::X * 60.0), true);

    physics.step(&mut world);

    assert!(world_position(&world, parent).x > 2.5);
    assert!(world_position(&world, child).abs_diff_eq(initial, 1e-5));
}

#[test]
fn a_character_moves_in_world_space_and_keeps_its_pose_under_a_moving_parent() {
    let mut world = world();
    let parent = spawn(&mut world, Transform3D::from_xyz(5.0, 0.0, 0.0));
    let character = spawn(&mut world, Transform3D::from_xyz(0.0, 2.0, 0.0));
    world.insert_component(character, CharacterBody::default());
    world.insert_component(character, Collider3D::default());
    attach(&mut world, character, parent);
    let floor = spawn(&mut world, Transform3D::from_xyz(5.0, -0.5, 0.0));
    world.insert_component(
        floor,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: Vec3::new(2.0, 0.5, 2.0),
            },
            ..Default::default()
        },
    );
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let movement = physics
        .move_and_slide(&CharacterMove3D {
            entity: character,
            position: Vec3::new(0.0, 2.0, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::new(0.0, -120.0, 0.0),
            settings: phi_scene::CharacterBody {
                safe_margin: 0.01,
                floor_max_angle: std::f32::consts::FRAC_PI_4,
                ..Default::default()
            },
            fixed_dt: 1.0 / 60.0,
        })
        .unwrap();
    assert!(movement.floor_normal.is_some());
    assert!((movement.position.y - 0.51).abs() < 0.03);
    world
        .get_component_mut::<Transform3D>(character)
        .unwrap()
        .position = movement.position;
    world
        .get_component_mut::<Transform3D>(parent)
        .unwrap()
        .position
        .x = 10.0;
    physics.step(&mut world);

    let position = world_position(&world, character);
    assert!((position.x - 5.0).abs() < 1e-4);
    assert!((position.y - 0.51).abs() < 0.03);
}

#[test]
fn an_impulse_to_a_dynamic_child_changes_its_world_pose() {
    use phi_scene::{apply_scene_command, SceneCommand};

    let mut world = world();
    let parent = spawn(&mut world, Transform3D::from_xyz(3.0, 0.0, 0.0));
    let child = spawn(&mut world, Transform3D::default());
    body(&mut world, child, BodyKind::Dynamic);
    attach(&mut world, child, parent);
    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);
    apply_scene_command(
        &mut world,
        SceneCommand::ApplyImpulse {
            id: child.to_u64(),
            impulse: Vec3::X * 12.0,
            at: None,
        },
    )
    .unwrap();

    physics.step(&mut world);

    assert!(world_position(&world, child).x > 3.1);
}

#[test]
fn parent_rotation_uses_the_local_quaternion_chain_even_with_shear() {
    let mut world = world();
    let outer_rotation = Quat::from_rotation_y(0.7);
    let inner_rotation = Quat::from_rotation_x(0.8);
    let body_rotation = Quat::from_rotation_z(-0.4);
    let outer = spawn(
        &mut world,
        Transform3D::default()
            .with_rotation(outer_rotation)
            .with_scale(Vec3::new(1.0, 2.0, 3.0)),
    );
    let inner = spawn(
        &mut world,
        Transform3D::default().with_rotation(inner_rotation),
    );
    let child = spawn(
        &mut world,
        Transform3D::default().with_rotation(body_rotation),
    );
    attach(&mut world, inner, outer);
    attach(&mut world, child, inner);
    body(&mut world, child, BodyKind::Dynamic);

    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let handle = physics.bodies[&child.index].handle;
    let actual = Quat::from_array(physics.rapier.bodies[handle].rotation().to_array());
    let expected = (outer_rotation * inner_rotation * body_rotation).normalize();
    assert!(
        actual.abs_diff_eq(expected, 1e-6),
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn a_kinematic_child_at_phase_start_is_at_the_new_parent_pose_for_queries() {
    let mut world = world();
    let parent = spawn(&mut world, Transform3D::from_xyz(3.0, 0.0, 0.0));
    let child = spawn(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
    attach(&mut world, child, parent);
    body(&mut world, child, BodyKind::Kinematic);
    world.insert_component(child, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    let ray = RayQuery3D {
        from: Vec3::ZERO,
        direction: Vec3::X,
        max_distance: 20.0,
        options: QueryOptions3D::default(),
    };

    physics.prepare_queries(&world);
    assert_eq!(
        physics
            .intersect_ray("test", &ray)
            .unwrap()
            .unwrap()
            .point
            .x,
        4.5
    );
    world
        .get_component_mut::<Transform3D>(parent)
        .unwrap()
        .position
        .x = 8.0;
    physics.prepare_queries(&world);
    assert_eq!(
        physics
            .intersect_ray("test", &ray)
            .unwrap()
            .unwrap()
            .point
            .x,
        9.5
    );
    physics.step(&mut world);
    let handle = physics.bodies[&child.index].handle;
    assert_eq!(physics.rapier.bodies[handle].linvel().length(), 0.0);
}

#[test]
fn a_kinematic_child_keeps_motion_from_a_simulated_parent_between_phases() {
    let mut world = world();
    let parent = spawn(&mut world, Transform3D::default());
    body(&mut world, parent, BodyKind::Dynamic);
    let platform = spawn(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
    body(&mut world, platform, BodyKind::Kinematic);
    world.insert_component(platform, Collider3D::default());
    attach(&mut world, platform, parent);
    let pushed = spawn(&mut world, Transform3D::from_xyz(3.0, 0.0, 0.0));
    body(&mut world, pushed, BodyKind::Dynamic);
    world.insert_component(pushed, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);
    let parent_handle = physics.bodies[&parent.index].handle;
    let platform_handle = physics.bodies[&platform.index].handle;
    physics.rapier.bodies[parent_handle].set_linvel(rapier_math::vector(Vec3::X * 12.0), true);

    for _ in 0..5 {
        physics.prepare_queries(&world);
        physics.step(&mut world);
    }

    assert!(physics.rapier.bodies[platform_handle].linvel().x > 0.0);
    assert!(world_position(&world, pushed).x > 3.5);
}

#[test]
fn a_query_finds_a_kinematic_child_after_its_moving_parent_stops() {
    let mut world = world();
    let parent = spawn(&mut world, Transform3D::default());
    body(&mut world, parent, BodyKind::Dynamic);
    let child = spawn(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
    body(&mut world, child, BodyKind::Kinematic);
    world.insert_component(child, Collider3D::default());
    attach(&mut world, child, parent);
    let mut physics = PhysicsWorld3D::default();
    let mut ray = RayQuery3D {
        from: Vec3::ZERO,
        direction: Vec3::X,
        max_distance: 20.0,
        options: QueryOptions3D::default(),
    };
    physics.step(&mut world);
    let parent_handle = physics.bodies[&parent.index].handle;
    // One step moves the parent far enough that the child leaves its old tree box.
    physics.rapier.bodies[parent_handle].set_linvel(rapier_math::vector(Vec3::Y * 600.0), true);
    physics.prepare_queries(&world);
    physics.step(&mut world);
    physics.prepare_queries(&world);
    let _ = physics.intersect_ray("test", &ray).unwrap();
    physics.rapier.bodies[parent_handle].set_linvel(rapier_math::vector(Vec3::ZERO), true);

    physics.step(&mut world);
    physics.prepare_queries(&world);

    ray.from.y = physics.body(child).unwrap().translation().y;
    assert!(ray.from.y > 1.0);
    assert_eq!(
        physics.intersect_ray("test", &ray).unwrap().unwrap().entity,
        child
    );
}

#[test]
fn a_singular_parent_logs_once_for_each_time_that_it_becomes_singular() {
    let mut world = world();
    let parent = spawn(
        &mut world,
        Transform3D {
            scale: Vec3::ZERO,
            ..Default::default()
        },
    );
    let child = spawn(&mut world, Transform3D::default());
    attach(&mut world, child, parent);
    world.insert_component(child, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    let mut steps = |world: &mut World, scale: Vec3, count: usize| {
        world
            .get_component_mut::<Transform3D>(parent)
            .unwrap()
            .scale = scale;
        for _ in 0..count {
            physics.step(world);
        }
    };

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        steps(&mut world, Vec3::ZERO, 60);
        steps(&mut world, Vec3::ONE, 5);
        steps(&mut world, Vec3::ZERO, 60);
    });

    assert_eq!(log.matches("singular parent transform").count(), 2, "{log}");
}
