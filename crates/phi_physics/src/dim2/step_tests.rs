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
/// The near edge of each step and slope.
const EDGE: f32 = 1.0;
const SLOPE_60: f32 = FRAC_PI_3;
/// The two results of a scene and its mirror differ only by this rounding.
const MIRROR_TOLERANCE: f32 = 1e-3;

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
                settings: CharacterBody::default(),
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

fn walk_into_a_slope(side: Side, angle: f32) -> Vec2 {
    let scene = |world: &mut World| slope(world, side, Vec2::new(EDGE, 0.0), angle);
    simulate(scene, side, START, WALK_SPEED, 90)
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

#[test]
fn a_character_takes_a_step_of_0_2_to_the_left() {
    let (left, _) = mirrored(|side| walk_onto_a_step(side, 0.2));
    assert_on_top_of_the_step(left, 0.2);
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_to_the_left() {
    let (left, _) = mirrored(|side| fall_onto_a_slope(side, SLOPE_60));
    assert!(
        left.x > -(EDGE + 0.5),
        "the character did not slide: {left}"
    );
}

// Fault: a character that walks into a steep slope climbs it, in 2D and 3D. On the slope, the
// slide of the velocity in `slide_velocity` gives the velocity a part that goes up, so the next
// move is not a grounded move. The Bug card of this fault adds a height limit here. Until then
// the test checks only that the two sides agree.
#[test]
fn a_character_that_walks_into_a_slope_of_60_degrees_moves_as_the_mirror_of_the_right() {
    mirrored(|side| walk_into_a_slope(side, SLOPE_60));
}
