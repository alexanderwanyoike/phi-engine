use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use phi_core::{Transform2D, Vec2, World};
use phi_scene::{world_transform_2d, BodyImpulse2D, BodyImpulses2D, BodyKind, CharacterBody};

use super::scene::{
    add_body, edit, ray_to_the_right, set_velocity, spawn, spawn_part, weightless_world,
    world_position,
};
use crate::{CharacterMove2D, PhysicsWorld2D};

#[test]
fn a_static_or_bodyless_child_teleports_with_its_parent() {
    for kind in [None, Some(BodyKind::Static)] {
        let mut world = weightless_world();
        let parent = spawn(&mut world, Transform2D::from_xy(3.0, 0.0), None);
        let child = spawn_part(&mut world, Transform2D::from_xy(2.0, 0.0), Some(parent));
        if let Some(kind) = kind {
            add_body(&mut world, child, kind);
        }
        let mut physics = PhysicsWorld2D::default();

        physics.prepare_queries(&world);
        let hit = ray_to_the_right(&mut physics, 0.0).unwrap();
        assert_eq!((hit.entity, hit.point), (child, Vec2::new(4.5, 0.0)));

        edit(&mut world, parent).position.x = 5.0;
        physics.prepare_queries(&world);
        let hit = ray_to_the_right(&mut physics, 0.0).unwrap();
        assert_eq!((hit.entity, hit.point), (child, Vec2::new(6.5, 0.0)));
        assert_eq!(physics.body(child).unwrap().linvel().length(), 0.0);
    }
}

#[test]
fn a_kinematic_child_of_a_moving_parent_pushes_a_dynamic_body() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::default(), None);
    let platform = spawn_part(&mut world, Transform2D::default(), Some(parent));
    add_body(&mut world, platform, BodyKind::Kinematic);
    let pushed = spawn_part(&mut world, Transform2D::from_xy(1.0, 0.0), None);
    add_body(&mut world, pushed, BodyKind::Dynamic);

    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    for step in 1..=5 {
        physics.prepare_queries(&world);
        edit(&mut world, parent).position.x = step as f32 * 0.2;
        physics.step(&mut world);
    }

    assert!(physics.body(platform).unwrap().linvel().x > 0.0);
    assert!(world_position(&world, pushed).x > 1.5);
}

#[test]
fn a_dynamic_child_keeps_its_world_pose_when_a_parent_moves_or_turns() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::from_xy(10.0, 0.0), None);
    let child = spawn(&mut world, Transform2D::from_xy(2.0, 3.0), Some(parent));
    add_body(&mut world, child, BodyKind::Dynamic);
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    let pose = |world: &World| world_transform_2d(world, child).unwrap().affine;
    let first = pose(&world);

    *edit(&mut world, parent) = Transform2D::from_xy(100.0, 0.0).with_rotation(FRAC_PI_2);
    physics.prepare_queries(&world);
    physics.step(&mut world);
    assert!(pose(&world)
        .translation
        .abs_diff_eq(first.translation, 1e-4));
    assert!(pose(&world).matrix2.abs_diff_eq(first.matrix2, 1e-5));

    edit(&mut world, child).position.x += 2.0;
    let edited = world_position(&world, child);
    physics.step(&mut world);
    assert!(world_position(&world, child).abs_diff_eq(edited, 1e-4));
}

/// The child has the lower index, so only the depth in the tree gives the order.
#[test]
fn a_dynamic_parent_writes_its_new_pose_before_its_dynamic_child() {
    use phi_scene::{set_parent, KeepTransform};

    let mut world = weightless_world();
    let child = spawn(&mut world, Transform2D::from_xy(3.0, 0.0), None);
    let parent = spawn(&mut world, Transform2D::from_xy(2.0, 0.0), None);
    add_body(&mut world, parent, BodyKind::Dynamic);
    add_body(&mut world, child, BodyKind::Dynamic);
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    let first = world_position(&world, child);

    set_velocity(&mut physics, parent, Vec2::X * 60.0);
    physics.step(&mut world);

    assert!(world_position(&world, parent).x > 2.5);
    assert!(world_position(&world, child).abs_diff_eq(first, 1e-5));
}

#[test]
fn a_character_moves_in_world_space_and_keeps_its_pose_under_a_moving_parent() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::from_xy(5.0, 0.0), None);
    let character = spawn_part(&mut world, Transform2D::from_xy(0.0, 2.0), Some(parent));
    world.insert_component(character, CharacterBody::default());
    let floor = Transform2D::from_xy(5.0, -0.5).with_scale(4.0, 1.0);
    spawn_part(&mut world, floor, None);
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);

    let movement = physics
        .move_and_slide(&CharacterMove2D {
            entity: character,
            position: Vec2::new(0.0, 2.0),
            rotation: 0.0,
            velocity: Vec2::new(0.0, -120.0),
            settings: CharacterBody {
                safe_margin: 0.01,
                floor_max_angle: FRAC_PI_4,
                ..Default::default()
            },
            fixed_dt: 1.0 / 60.0,
        })
        .unwrap();
    assert!(movement.floor_normal.is_some());
    assert!((movement.position.y - 0.51).abs() < 0.03);
    edit(&mut world, character).position = movement.position;
    edit(&mut world, parent).position.x = 10.0;
    physics.step(&mut world);

    let position = world_position(&world, character);
    assert!(
        position.abs_diff_eq(Vec2::new(5.0, movement.position.y), 1e-4),
        "{position}"
    );
}

/// The parent has a quarter turn. The impulse is in world space, so it moves the child along the
/// x axis of the world, and not along the x axis of the parent.
#[test]
fn an_impulse_to_a_dynamic_child_changes_its_world_pose() {
    let mut world = weightless_world();
    let parent = Transform2D::from_xy(3.0, 0.0).with_rotation(FRAC_PI_2);
    let parent = spawn(&mut world, parent, None);
    let child = spawn(&mut world, Transform2D::default(), Some(parent));
    add_body(&mut world, child, BodyKind::Dynamic);
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    world.insert_resource(BodyImpulses2D(vec![BodyImpulse2D {
        entity: child,
        impulse: Vec2::X * 12.0,
        at: None,
    }]));

    physics.step(&mut world);

    // The body has a mass of 1, so its speed is 12 units in each second.
    let position = world_position(&world, child);
    assert!(
        position.abs_diff_eq(Vec2::new(3.2, 0.0), 1e-4),
        "{position}"
    );
}

#[test]
fn the_angle_of_a_child_is_the_sum_of_its_chain_also_with_a_skew() {
    let mut world = weightless_world();
    let outer = Transform2D::default()
        .with_rotation(0.7)
        .with_scale(1.0, 3.0);
    let outer = spawn(&mut world, outer, None);
    let inner = spawn(
        &mut world,
        Transform2D::default().with_rotation(0.8),
        Some(outer),
    );
    let child = spawn(
        &mut world,
        Transform2D::default().with_rotation(-0.4),
        Some(inner),
    );
    add_body(&mut world, child, BodyKind::Dynamic);

    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let angle = physics.body(child).unwrap().rotation().angle();
    assert!((angle - 1.1).abs() < 1e-6, "{angle}");
}

#[test]
fn a_kinematic_child_at_phase_start_is_at_the_new_parent_pose_for_queries() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::from_xy(3.0, 0.0), None);
    let child = spawn_part(&mut world, Transform2D::from_xy(2.0, 0.0), Some(parent));
    add_body(&mut world, child, BodyKind::Kinematic);
    let mut physics = PhysicsWorld2D::default();

    for (x, edge) in [(3.0, 4.5), (8.0, 9.5)] {
        edit(&mut world, parent).position.x = x;
        physics.prepare_queries(&world);
        let hit = ray_to_the_right(&mut physics, 0.0).unwrap();
        assert_eq!(hit.point.x, edge);
    }
    physics.step(&mut world);
    assert_eq!(physics.body(child).unwrap().linvel().length(), 0.0);
}

#[test]
fn a_kinematic_child_keeps_motion_from_a_simulated_parent_between_phases() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::default(), None);
    add_body(&mut world, parent, BodyKind::Dynamic);
    let platform = spawn_part(&mut world, Transform2D::from_xy(2.0, 0.0), Some(parent));
    add_body(&mut world, platform, BodyKind::Kinematic);
    let pushed = spawn_part(&mut world, Transform2D::from_xy(3.0, 0.0), None);
    add_body(&mut world, pushed, BodyKind::Dynamic);
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    set_velocity(&mut physics, parent, Vec2::X * 12.0);

    for _ in 0..5 {
        physics.prepare_queries(&world);
        physics.step(&mut world);
    }

    assert!(physics.body(platform).unwrap().linvel().x > 0.0);
    assert!(world_position(&world, pushed).x > 3.5);
}

#[test]
fn a_query_finds_a_kinematic_child_after_its_moving_parent_stops() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::default(), None);
    add_body(&mut world, parent, BodyKind::Dynamic);
    let child = spawn_part(&mut world, Transform2D::from_xy(2.0, 0.0), Some(parent));
    add_body(&mut world, child, BodyKind::Kinematic);
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    // One step moves the parent far enough that the child leaves its old tree box.
    set_velocity(&mut physics, parent, Vec2::Y * 600.0);
    physics.prepare_queries(&world);
    physics.step(&mut world);
    physics.prepare_queries(&world);
    let _ = ray_to_the_right(&mut physics, 0.0);
    set_velocity(&mut physics, parent, Vec2::ZERO);

    physics.step(&mut world);
    physics.prepare_queries(&world);

    let y = physics.body(child).unwrap().translation().y;
    assert!(y > 1.0, "{y}");
    let hit = ray_to_the_right(&mut physics, y).unwrap();
    assert_eq!(hit.entity, child);
}

#[test]
fn a_singular_parent_logs_once_for_each_time_that_it_becomes_singular() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::default(), None);
    spawn_part(&mut world, Transform2D::default(), Some(parent));
    let mut physics = PhysicsWorld2D::default();
    let mut steps = |world: &mut World, scale: Vec2, count: usize| {
        edit(world, parent).scale = scale;
        for _ in 0..count {
            physics.step(world);
        }
    };

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        steps(&mut world, Vec2::ZERO, 60);
        steps(&mut world, Vec2::ONE, 5);
        steps(&mut world, Vec2::ZERO, 60);
    });

    assert_eq!(log.matches("singular parent transform").count(), 2, "{log}");
}
