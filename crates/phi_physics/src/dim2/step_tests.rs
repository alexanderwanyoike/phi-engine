//! A 2D character takes steps and slopes in the same way to the left and to the right.
//!
//! The character is a rectangle, because the round end of a capsule can slide up over the
//! corner of a low step.

use std::f32::consts::FRAC_PI_3;

use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{CharacterBody, Collider2D, ColliderShape2D};

use super::scene::weightless_world;
use crate::{CharacterMove2D, PhysicsWorld2D};

const FIXED_DT: f32 = 1.0 / 60.0;
const GRAVITY: f32 = 15.0;
const WALK_SPEED: f32 = 3.0;
const CHARACTER_HALF_EXTENTS: Vec2 = Vec2::new(0.25, 0.5);
/// The character starts on the floor, with the default gap of 0.01 below it.
const START: Vec2 = Vec2::new(0.0, 0.51);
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
const SLOPE_30: f32 = std::f32::consts::FRAC_PI_6;
const SLOPE_60: f32 = FRAC_PI_3;
/// The two results of a scene and its mirror differ by less than this. The shape cast of parry2d
/// gives about 0.5 mm of difference at the first contact of a shape and of its mirror, and this
/// grows during a slide.
const MIRROR_TOLERANCE: f32 = 0.05;

/// The direction of a scene. The scenes are made for `Right`, and `Left` is their mirror.
#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

impl Side {
    fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }

    fn point(self, x: f32, y: f32) -> Vec2 {
        Vec2::new(self.sign() * x, y)
    }
}

fn spawn_box(world: &mut World, side: Side, center: Vec2, half_extents: Vec2, angle: f32) {
    let entity = world.spawn();
    let transform =
        Transform2D::from_xy(side.sign() * center.x, center.y).with_rotation(side.sign() * angle);
    world.insert_component(entity, transform);
    world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Rectangle { half_extents },
            ..Default::default()
        },
    );
}

/// A flat floor with its top at 0.
fn floor(world: &mut World) {
    spawn_box(
        world,
        Side::Right,
        Vec2::new(0.0, -0.5),
        Vec2::new(20.0, 0.5),
        0.0,
    );
}

/// A step of `height` from the edge.
fn step(world: &mut World, side: Side, height: f32) {
    let half_extents = Vec2::new(2.0, height / 2.0);
    spawn_box(
        world,
        side,
        Vec2::new(EDGE + 2.0, height / 2.0),
        half_extents,
        0.0,
    );
}

/// A surface that goes up at `angle` from `start`.
fn slope(world: &mut World, side: Side, start: Vec2, angle: f32) {
    let half_extents = Vec2::new(4.0, 0.5);
    let corner = Vec2::from_angle(angle).rotate(Vec2::new(-half_extents.x, half_extents.y));
    spawn_box(world, side, start - corner, half_extents, angle);
}

/// The height of the surface of a slope from the edge, at `x`.
fn slope_height(x: f32, angle: f32) -> f32 {
    (x - EDGE) * angle.tan()
}

fn character_world(scene: impl FnOnce(&mut World)) -> (World, Entity) {
    let mut world = weightless_world();
    floor(&mut world);
    scene(&mut world);
    let character = world.spawn();
    world.insert_component(character, Transform2D::from_xy(START.x, START.y));
    world.insert_component(character, CharacterBody::default());
    world.insert_component(
        character,
        Collider2D {
            shape: ColliderShape2D::Rectangle {
                half_extents: CHARACTER_HALF_EXTENTS,
            },
            ..Default::default()
        },
    );
    (world, character)
}

/// Moves the character as a platformer does, with a horizontal speed of `walk` to the side, and
/// gives its last position. Gravity applies only when the last move had no floor.
fn simulate(
    scene: impl FnOnce(&mut World),
    side: Side,
    start: Vec2,
    walk: f32,
    steps: usize,
) -> Vec2 {
    simulate_with(CharacterBody::default(), scene, side, start, walk, steps)
}

fn simulate_with(
    settings: CharacterBody,
    scene: impl FnOnce(&mut World),
    side: Side,
    start: Vec2,
    walk: f32,
    steps: usize,
) -> Vec2 {
    let (world, character) = character_world(scene);
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let mut position = side.point(start.x, start.y);
    let mut velocity = Vec2::ZERO;
    let mut on_floor = false;
    for _ in 0..steps {
        if !on_floor {
            velocity.y -= GRAVITY * FIXED_DT;
        }
        velocity.x = side.sign() * walk;
        let movement = physics
            .move_and_slide(&CharacterMove2D {
                entity: character,
                position,
                rotation: 0.0,
                velocity,
                settings,
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        position = movement.position;
        velocity = movement.velocity;
        on_floor = movement.floor_normal.is_some();
    }
    position
}

/// Runs a scene to each side, and checks that the left result is the mirror of the right result.
fn mirrored(run: impl Fn(Side) -> Vec2) -> (Vec2, Vec2) {
    let right = run(Side::Right);
    let left = run(Side::Left);
    let mirror = Vec2::new(-right.x, right.y);
    assert!(
        left.abs_diff_eq(mirror, MIRROR_TOLERANCE),
        "the left result {left} is not the mirror of the right result {right}"
    );
    (left, right)
}

fn walk_onto_a_step(side: Side, height: f32) -> Vec2 {
    simulate(
        |world| step(world, side, height),
        side,
        START,
        WALK_SPEED,
        90,
    )
}

/// A character that falls onto a slope, at 1 unit from the edge, with no input.
fn fall_onto_a_slope(side: Side, angle: f32) -> Vec2 {
    let x = EDGE + 1.0;
    let start = Vec2::new(x, slope_height(x + CHARACTER_HALF_EXTENTS.x, angle) + 0.8);
    let scene = |world: &mut World| slope(world, side, Vec2::new(EDGE, 0.0), angle);
    simulate(scene, side, start, 0.0, 120)
}

fn assert_on_top_of_the_step(position: Vec2, height: f32) {
    assert!(
        position.x.abs() > EDGE + 1.0,
        "the character did not pass the edge: {position}"
    );
    let top = height + START.y;
    assert!(
        (position.y - top).abs() < 0.02,
        "the character is not on the step: {position}"
    );
}

/// A low step with a steep ramp that starts at its top edge. With the default step height, the
/// ramp is in the way of the move forward above the step, so the controller does not look at the
/// angle of the ramp. A higher step limit lets the controller find the ramp below it.
fn walk_onto_a_step_with_a_steep_ramp(side: Side) -> Vec2 {
    let scene = |world: &mut World| {
        step(world, side, 0.2);
        slope(world, side, Vec2::new(EDGE, 0.2), SLOPE_60);
    };
    simulate_with(HIGH_STEPS, scene, side, START, WALK_SPEED, 90)
}

fn assert_at_the_foot(position: Vec2) {
    let touch = EDGE - CHARACTER_HALF_EXTENTS.x;
    assert!(
        position.x.abs() < touch + 0.01,
        "the character passed the edge: {position}"
    );
    assert!(
        position.y < START.y + 0.02,
        "the character went up: {position}"
    );
}

#[test]
fn a_character_takes_a_step_of_0_2_to_the_right() {
    assert_on_top_of_the_step(walk_onto_a_step(Side::Right, 0.2), 0.2);
}

#[test]
fn a_character_takes_a_step_of_0_2_to_the_left() {
    let (left, _) = mirrored(|side| walk_onto_a_step(side, 0.2));
    assert_on_top_of_the_step(left, 0.2);
}

#[test]
fn a_step_of_0_5_stops_a_character_to_the_right() {
    assert_at_the_foot(walk_onto_a_step(Side::Right, 0.5));
}

#[test]
fn a_step_of_0_5_stops_a_character_to_the_left() {
    let (left, _) = mirrored(|side| walk_onto_a_step(side, 0.5));
    assert_at_the_foot(left);
}

#[test]
fn a_character_stays_on_a_slope_of_30_degrees_to_the_right() {
    let position = fall_onto_a_slope(Side::Right, SLOPE_30);
    assert!(
        (position.x - (EDGE + 1.0)).abs() < 0.02,
        "the character slid: {position}"
    );
}

#[test]
fn a_character_stays_on_a_slope_of_30_degrees_to_the_left() {
    let (left, _) = mirrored(|side| fall_onto_a_slope(side, SLOPE_30));
    assert!(
        (left.x + EDGE + 1.0).abs() < 0.02,
        "the character slid: {left}"
    );
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_to_the_right() {
    let position = fall_onto_a_slope(Side::Right, SLOPE_60);
    assert!(
        position.x < EDGE + 0.5,
        "the character did not slide: {position}"
    );
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_to_the_left() {
    let (left, _) = mirrored(|side| fall_onto_a_slope(side, SLOPE_60));
    assert!(
        left.x > -(EDGE + 0.5),
        "the character did not slide: {left}"
    );
}

#[test]
fn a_steep_ramp_on_a_low_step_stops_a_character_to_the_right() {
    assert_at_the_foot(walk_onto_a_step_with_a_steep_ramp(Side::Right));
}

#[test]
fn a_steep_ramp_on_a_low_step_stops_a_character_to_the_left() {
    let (left, _) = mirrored(walk_onto_a_step_with_a_steep_ramp);
    assert_at_the_foot(left);
}
