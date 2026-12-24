//! A 3D character takes steps and slopes in the same way in each direction. The 2D tests in
//! `dim2/step_tests.rs` have the same scenes.
//!
//! The character is a box, because the round end of a capsule can slide up over the corner of a
//! low step.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI};

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{CharacterBody, Collider3D, ColliderShape3D};

use crate::{CharacterMove3D, PhysicsSettings, PhysicsWorld3D};

const FIXED_DT: f32 = 1.0 / 60.0;
const GRAVITY: f32 = 15.0;
const WALK_SPEED: f32 = 3.0;
const CHARACTER_HALF_EXTENTS: Vec3 = Vec3::new(0.25, 0.5, 0.25);
/// The character starts on the floor, with the default gap of 0.01 below it.
const START: Vec3 = Vec3::new(0.0, 0.51, 0.0);
/// A character that can take steps up to 0.5.
const HIGH_STEPS: CharacterBody = CharacterBody {
    max_step_height: 0.5,
    floor_max_angle: std::f32::consts::FRAC_PI_4,
    floor_snap_length: 0.1,
    safe_margin: 0.01,
    min_step_width: 0.1,
};
/// The near edge of each step and slope.
const EDGE: f32 = 1.0;
const SLOPE_30: f32 = FRAC_PI_6;
const SLOPE_60: f32 = FRAC_PI_3;
/// The results in two directions differ by less than this. A turned box gives contact points with
/// a small error, so the tolerance is larger than in 2D.
const TURN_TOLERANCE: f32 = 0.01;

/// The turns about Y from +X to the four directions. The scenes are made for +X.
const DIRECTIONS: [f32; 4] = [0.0, PI, FRAC_PI_2, -FRAC_PI_2];

fn spawn_box(world: &mut World, turn: Quat, center: Vec3, half_extents: Vec3, angle: f32) {
    let entity = world.spawn();
    let transform = Transform3D {
        position: turn * center,
        rotation: turn * Quat::from_rotation_z(angle),
        scale: Vec3::ONE,
    };
    world.insert_component(entity, transform);
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box { half_extents },
            ..Default::default()
        },
    );
}

/// A flat floor with its top at 0.
fn floor(world: &mut World) {
    let half_extents = Vec3::new(20.0, 0.5, 20.0);
    spawn_box(
        world,
        Quat::IDENTITY,
        Vec3::new(0.0, -0.5, 0.0),
        half_extents,
        0.0,
    );
}

/// A step of `height` from the edge.
fn step(world: &mut World, turn: Quat, height: f32) {
    let half_extents = Vec3::new(2.0, height / 2.0, 4.0);
    let center = Vec3::new(EDGE + 2.0, height / 2.0, 0.0);
    spawn_box(world, turn, center, half_extents, 0.0);
}

/// A surface that goes up at `angle` from `start`.
fn slope(world: &mut World, turn: Quat, start: Vec3, angle: f32) {
    let half_extents = Vec3::new(4.0, 0.5, 4.0);
    let corner = Quat::from_rotation_z(angle) * Vec3::new(-half_extents.x, half_extents.y, 0.0);
    spawn_box(world, turn, start - corner, half_extents, angle);
}

/// The height of the surface of a slope from the edge, at `x`.
fn slope_height(x: f32, angle: f32) -> f32 {
    (x - EDGE) * angle.tan()
}

fn character_world(scene: impl FnOnce(&mut World)) -> (World, Entity) {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    floor(&mut world);
    scene(&mut world);
    let character = world.spawn();
    world.insert_component(character, Transform3D::from_xyz(START.x, START.y, START.z));
    world.insert_component(character, CharacterBody::default());
    world.insert_component(
        character,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: CHARACTER_HALF_EXTENTS,
            },
            ..Default::default()
        },
    );
    (world, character)
}

/// Moves the character as a platformer does, with a horizontal speed of `walk` in the direction
/// of `turn`, and gives its last position in the frame of the scene for +X. Gravity applies only
/// when the last move had no floor.
fn simulate(
    scene: impl FnOnce(&mut World),
    turn: Quat,
    start: Vec3,
    walk: f32,
    steps: usize,
) -> Vec3 {
    simulate_with(CharacterBody::default(), scene, turn, start, walk, steps)
}

fn simulate_with(
    settings: CharacterBody,
    scene: impl FnOnce(&mut World),
    turn: Quat,
    start: Vec3,
    walk: f32,
    steps: usize,
) -> Vec3 {
    let (world, character) = character_world(scene);
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let mut position = turn * start;
    let mut velocity = Vec3::ZERO;
    let mut on_floor = false;
    for _ in 0..steps {
        if !on_floor {
            velocity.y -= GRAVITY * FIXED_DT;
        }
        let horizontal = turn * Vec3::new(walk, 0.0, 0.0);
        velocity.x = horizontal.x;
        velocity.z = horizontal.z;
        let movement = physics
            .move_and_slide(&CharacterMove3D {
                entity: character,
                position,
                rotation: Quat::IDENTITY,
                velocity,
                settings,
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        position = movement.position;
        velocity = movement.velocity;
        on_floor = movement.floor_normal.is_some();
    }
    turn.inverse() * position
}

/// Runs a scene in each direction, checks that all results agree, and gives the result for +X.
fn in_each_direction(run: impl Fn(Quat) -> Vec3) -> Vec3 {
    let results = DIRECTIONS.map(|angle| run(Quat::from_rotation_y(angle)));
    for (angle, result) in DIRECTIONS.iter().zip(results) {
        assert!(
            result.abs_diff_eq(results[0], TURN_TOLERANCE),
            "the result {result} after a turn of {angle} is not the result {} for +X",
            results[0]
        );
    }
    results[0]
}

fn walk_onto_a_step(turn: Quat, height: f32) -> Vec3 {
    simulate(
        |world| step(world, turn, height),
        turn,
        START,
        WALK_SPEED,
        90,
    )
}

/// A character that falls onto a slope, at 1 unit from the edge, with no input.
fn fall_onto_a_slope(turn: Quat, angle: f32) -> Vec3 {
    let x = EDGE + 1.0;
    let height = slope_height(x + CHARACTER_HALF_EXTENTS.x, angle) + 0.8;
    let scene = |world: &mut World| slope(world, turn, Vec3::new(EDGE, 0.0, 0.0), angle);
    simulate(scene, turn, Vec3::new(x, height, 0.0), 0.0, 120)
}

/// A low step with a steep ramp that starts at its top edge. With the default step height, the
/// ramp is in the way of the move forward above the step, so the controller does not look at the
/// angle of the ramp. A higher step limit lets the controller find the ramp below it.
fn walk_onto_a_step_with_a_steep_ramp(turn: Quat) -> Vec3 {
    let scene = |world: &mut World| {
        step(world, turn, 0.2);
        slope(world, turn, Vec3::new(EDGE, 0.2, 0.0), SLOPE_60);
    };
    simulate_with(HIGH_STEPS, scene, turn, START, WALK_SPEED, 90)
}

fn assert_at_the_foot(position: Vec3) {
    let touch = EDGE - CHARACTER_HALF_EXTENTS.x;
    assert!(
        position.x < touch + 0.01,
        "the character passed the edge: {position}"
    );
    assert!(
        position.y < START.y + 0.02,
        "the character went up: {position}"
    );
}

#[test]
fn a_character_takes_a_step_of_0_2_in_each_direction() {
    let position = in_each_direction(|turn| walk_onto_a_step(turn, 0.2));
    assert!(
        position.x > EDGE + 1.0,
        "the character did not pass the edge: {position}"
    );
    let top = 0.2 + START.y;
    assert!(
        (position.y - top).abs() < 0.02,
        "the character is not on the step: {position}"
    );
}

#[test]
fn a_step_of_0_5_stops_a_character_in_each_direction() {
    assert_at_the_foot(in_each_direction(|turn| walk_onto_a_step(turn, 0.5)));
}

#[test]
fn a_character_stays_on_a_slope_of_30_degrees_in_each_direction() {
    let position = in_each_direction(|turn| fall_onto_a_slope(turn, SLOPE_30));
    assert!(
        (position.x - (EDGE + 1.0)).abs() < 0.02,
        "the character slid: {position}"
    );
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_in_each_direction() {
    let position = in_each_direction(|turn| fall_onto_a_slope(turn, SLOPE_60));
    assert!(
        position.x < EDGE + 0.5,
        "the character did not slide: {position}"
    );
}

#[test]
fn a_steep_ramp_on_a_low_step_stops_a_character_in_each_direction() {
    assert_at_the_foot(in_each_direction(walk_onto_a_step_with_a_steep_ramp));
}
