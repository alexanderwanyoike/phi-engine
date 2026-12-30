use std::f32::consts::{FRAC_PI_2, PI};

use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{set_parent, world_transform_2d, Body, BodyKind, CharacterBody, KeepTransform};

use super::unit_square::unit_square;
use crate::{CharacterMove2D, PhysicsSettings, PhysicsWorld2D};

/// Rapier gives this angle back as -pi / 2.
const ANGLE: f32 = 3.0 * FRAC_PI_2;

/// The largest difference between the angle of the entity and the angle of its body. The second
/// part is the rounding of the test.
const LARGEST_ERROR: f32 = 1e-4 + 1e-6;

fn world(gravity_2d: Vec2) -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity_2d,
        ..Default::default()
    });
    world
}

fn spawn(world: &mut World, transform: Transform2D, kind: Option<Body>) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    world.insert_component(entity, unit_square());
    if let Some(body) = kind {
        world.insert_component(entity, body);
    }
    entity
}

fn dynamic() -> Body {
    Body {
        kind: BodyKind::Dynamic,
        ..Default::default()
    }
}

fn angle(world: &World, entity: Entity) -> f32 {
    world.get_component::<Transform2D>(entity).unwrap().rotation
}

fn spin(physics: &mut PhysicsWorld2D, entity: Entity, speed: f32) {
    let handle = physics.bodies[&entity.index].handle;
    physics.rapier.bodies[handle].set_angvel(speed, true);
}

/// The body must be where the scene draws its entity.
fn assert_at_its_place(world: &World, physics: &PhysicsWorld2D, entity: Entity) {
    let place = world_transform_2d(world, entity).unwrap().affine;
    let body = physics.body(entity).unwrap().position();
    let position = Vec2::from_array(body.translation.to_array());
    assert!(
        position.abs_diff_eq(place.translation, 1e-4),
        "{position} and {}",
        place.translation
    );
    let direction = place.transform_vector2(Vec2::X).to_angle();
    let error = turn(direction, body.rotation.angle()).abs();
    assert!(error <= LARGEST_ERROR, "{error}");
}

/// The turn from `from` to `to` along the short way.
fn turn(from: f32, to: f32) -> f32 {
    Vec2::from_angle(to - from).to_angle()
}

#[test]
fn a_locked_body_keeps_its_angle_when_other_bodies_hit_it() {
    let mut world = world(Vec2::new(0.0, -9.81));
    spawn(
        &mut world,
        Transform2D::from_xy(0.0, -0.5).with_scale(8.0, 1.0),
        None,
    );
    let locked = spawn(
        &mut world,
        Transform2D::from_xy(0.0, 1.0).with_rotation(ANGLE),
        Some(Body {
            lock_rotation: true,
            ..dynamic()
        }),
    );
    for x in [-0.6, 0.6] {
        for y in 0..4 {
            spawn(
                &mut world,
                Transform2D::from_xy(x, 4.0 + 3.0 * y as f32),
                Some(dynamic()),
            );
        }
    }
    let mut physics = PhysicsWorld2D::default();
    let mut moved = 0.0_f32;
    for step in 0..600 {
        physics.step(&mut world);
        assert_eq!(angle(&world, locked), ANGLE, "step {step}");
        moved = moved.max(physics.body(locked).unwrap().linvel().x.abs());
    }
    assert!(moved > 0.01, "the other bodies must hit it");
}

#[test]
fn a_body_that_rests_keeps_its_angle_while_it_sleeps() {
    let mut world = world(Vec2::new(0.0, -9.81));
    spawn(
        &mut world,
        Transform2D::from_xy(0.0, -0.5).with_scale(8.0, 1.0),
        None,
    );
    let body = spawn(
        &mut world,
        Transform2D::from_xy(0.0, 0.5).with_rotation(ANGLE),
        Some(dynamic()),
    );
    let mut physics = PhysicsWorld2D::default();
    for step in 0..600 {
        physics.step(&mut world);
        assert_eq!(angle(&world, body), ANGLE, "step {step}");
    }
    assert!(physics.body(body).unwrap().is_sleeping());
}

#[test]
fn a_real_turn_gives_an_angle_from_minus_pi_to_pi() {
    let mut world = world(Vec2::ZERO);
    let body = spawn(
        &mut world,
        Transform2D::default().with_rotation(ANGLE),
        Some(dynamic()),
    );
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    spin(&mut physics, body, 0.6);
    physics.step(&mut world);
    let turned = angle(&world, body);
    assert!((-PI..=PI).contains(&turned), "{turned}");
    assert!((turn(ANGLE, turned) - 0.01).abs() < 1e-4, "{turned}");
}

#[test]
fn a_very_slow_turn_adds_up_and_the_angle_stays_near_the_real_one() {
    let mut world = world(Vec2::ZERO);
    let body = spawn(
        &mut world,
        Transform2D::default().with_rotation(ANGLE),
        Some(dynamic()),
    );
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    // One step turns the body by 3e-5 radians, which is less than the largest error.
    let speed = 3e-5 * 60.0;
    for step in 0..100 {
        spin(&mut physics, body, if step < 50 { speed } else { 0.0 });
        physics.step(&mut world);
        let real = physics.body(body).unwrap().position().rotation.angle();
        let error = turn(real, angle(&world, body)).abs();
        assert!(error <= LARGEST_ERROR, "step {step}: {error}");
    }
    let total = turn(ANGLE, angle(&world, body));
    assert!(
        (total - 1.5e-3).abs() <= LARGEST_ERROR,
        "the whole turn: {total}"
    );
}

#[test]
fn a_character_below_a_parent_keeps_the_angle_of_its_script() {
    let mut world = world(Vec2::ZERO);
    let parent = world.spawn();
    world.insert_component(parent, Transform2D::from_xy(1.0, 2.0).with_rotation(0.3));
    let character = spawn(
        &mut world,
        Transform2D::default().with_rotation(ANGLE),
        None,
    );
    world.insert_component(character, CharacterBody::default());
    set_parent(&mut world, character, Some(parent), KeepTransform::Local).unwrap();
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_step(&mut world);
    for step in 0..60 {
        let local = *world.get_component::<Transform2D>(character).unwrap();
        let movement = physics
            .move_and_slide(&CharacterMove2D {
                entity: character,
                position: local.position,
                rotation: local.rotation,
                velocity: Vec2::X,
                settings: CharacterBody::default(),
                fixed_dt: 1.0 / 60.0,
            })
            .unwrap();
        world
            .get_component_mut::<Transform2D>(character)
            .unwrap()
            .position = movement.position;
        physics.step(&mut world);
        physics.prepare_step(&mut world);
        let angle = angle(&world, character);
        assert!((angle - ANGLE).abs() < 1e-5, "step {step}: {angle}");
        assert_at_its_place(&world, &physics, character);
    }
}

/// The matrix of the parent has the angle from -pi to pi only. An angle from the matrix jumps by a
/// full turn when the parent passes pi.
#[test]
fn a_dynamic_child_stays_when_a_script_turns_its_parent_past_pi() {
    let mut world = world(Vec2::ZERO);
    let parent = world.spawn();
    let turned = |angle| {
        Transform2D::from_xy(1.0, 2.0)
            .with_rotation(angle)
            .with_scale(2.0, 2.0)
    };
    world.insert_component(parent, turned(3.0));
    let child = spawn(
        &mut world,
        Transform2D::from_xy(0.5, 0.0).with_rotation(0.25),
        Some(dynamic()),
    );
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    let start = *physics.body(child).unwrap().position();
    for step in 0..30 {
        let parent_angle = 3.0 + 0.01 * step as f32;
        world.insert_component(parent, turned(parent_angle));
        physics.step(&mut world);
        assert_eq!(*physics.body(child).unwrap().position(), start);
        let expected = 3.25 - parent_angle;
        let angle = angle(&world, child);
        assert!((angle - expected).abs() < 1e-5, "step {step}: {angle}");
        assert_at_its_place(&world, &physics, child);
    }
}
