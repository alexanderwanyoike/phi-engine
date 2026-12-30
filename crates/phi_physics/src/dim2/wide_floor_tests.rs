//! A 2D character stands and walks on a floor that is much larger than the character.

use phi_core::{Transform2D, Vec2, World};
use phi_scene::{set_parent, Body, BodyKind, Collider2D, ColliderShape2D, KeepTransform};

use super::character_scene::{
    simulate, spawn_box, Run, Side, CAPSULE, CHARACTER_HALF_EXTENTS, SIDES, WALK_SPEED,
};

const HALF_SIZES: [f32; 4] = [40.0, 100.0, 200.0, 1000.0];
const HALF_THICKNESS: f32 = 0.5;
/// The middle of the top of the floor. The flat floor of the scene stays below it.
const TOP: Vec2 = Vec2::new(0.0, 40.0);
/// In degrees.
const TILTS: [f32; 2] = [0.0, 10.0];
const STEPS: usize = 3600;
/// The steps in which the character lands.
const LANDING: usize = 20;
/// The margin is 0.01. A miss lowers the character by about 0.0027.
const GAPS: std::ops::RangeInclusive<f32> = 0.0095..=0.0125;

pub(super) fn shapes() -> [ColliderShape2D; 3] {
    let half_extents = CHARACTER_HALF_EXTENTS;
    [
        ColliderShape2D::Rectangle { half_extents },
        CAPSULE,
        ColliderShape2D::Circle { radius: 0.5 },
    ]
}

/// The distance from the center of a shape to its last point against `normal`.
pub(super) fn reach(shape: &ColliderShape2D, normal: Vec2) -> f32 {
    match shape {
        ColliderShape2D::Rectangle { half_extents } => half_extents.dot(normal.abs()),
        ColliderShape2D::Circle { radius } => *radius,
        ColliderShape2D::Capsule { radius, height } => {
            radius + (height / 2.0 - radius) * normal.y.abs()
        }
        ColliderShape2D::Polygon { points } => points
            .iter()
            .map(|point| -point.dot(normal))
            .fold(f32::MIN, f32::max),
    }
}

fn one_box(world: &mut World, half_size: f32, tilt: f32) {
    let center = TOP - Vec2::from_angle(tilt).rotate(Vec2::Y) * HALF_THICKNESS;
    let half_extents = Vec2::new(half_size, HALF_THICKNESS);
    spawn_box(world, Side::Right, center, half_extents, tilt);
}

/// A body whose two colliders meet in the middle of the floor.
fn two_parts(world: &mut World, half_size: f32, tilt: f32) {
    let floor = world.spawn();
    let center = TOP - Vec2::from_angle(tilt).rotate(Vec2::Y) * HALF_THICKNESS;
    world.insert_component(
        floor,
        Transform2D::from_xy(center.x, center.y).with_rotation(tilt),
    );
    world.insert_component(
        floor,
        Body {
            kind: BodyKind::Static,
            ..Default::default()
        },
    );
    for side in [-1.0, 1.0] {
        let part = world.spawn();
        world.insert_component(part, Transform2D::from_xy(side * half_size / 2.0, 0.0));
        world.insert_component(
            part,
            Collider2D {
                shape: ColliderShape2D::Rectangle {
                    half_extents: Vec2::new(half_size / 2.0, HALF_THICKNESS),
                },
                ..Default::default()
            },
        );
        set_parent(world, part, Some(floor), KeepTransform::Local).unwrap();
    }
}

/// The character walks through the middle of the floor to each side, or stands at its start.
fn assert_stays_on(floor: fn(&mut World, f32, f32), walks: bool) {
    for side in SIDES {
        for shape in shapes() {
            for half_size in HALF_SIZES {
                for tilt in TILTS.map(f32::to_radians) {
                    let normal = Vec2::from_angle(tilt).rotate(Vec2::Y);
                    let speed = (half_size / 100.0).min(WALK_SPEED);
                    let across = Vec2::X * side.sign() * -30.0 * speed;
                    let height = (reach(&shape, normal) - across.dot(normal)) / normal.y + 0.03;
                    let run = Run {
                        shape: shape.clone(),
                        start: TOP + Vec2::new(-30.0 * speed, height),
                        walk: if walks { speed } else { 0.0 },
                        gravity_on_floor: true,
                        steps: STEPS,
                        ..Run::default()
                    };
                    let trace = simulate(|world| floor(world, half_size, tilt), side, run);
                    for (index, step) in trace.iter().enumerate().skip(LANDING) {
                        let gap = (step.position - TOP).dot(normal) - reach(&shape, normal);
                        assert!(
                            GAPS.contains(&gap) && step.on_floor,
                            "{shape:?} on a floor of half size {half_size} at {tilt} rad has a \
                             gap of {gap} in step {index} at {}",
                            step.position
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_character_stands_on_a_wide_floor() {
    assert_stays_on(one_box, false);
}

#[test]
fn a_character_walks_on_a_wide_floor() {
    assert_stays_on(one_box, true);
}

#[test]
fn a_character_walks_on_a_wide_floor_of_two_parts() {
    assert_stays_on(two_parts, true);
}
