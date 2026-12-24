//! A 3D character stands and walks on a floor that is much larger than the character.

use std::f32::consts::FRAC_PI_4;

use phi_core::{Quat, Transform3D, Vec3, World};
use phi_scene::{set_parent, Body, BodyKind, Collider3D, ColliderShape3D, KeepTransform};

use super::character_scene::{
    simulate, spawn_box, Run, CAPSULE, CHARACTER_HALF_EXTENTS, WALK_SPEED,
};

const HALF_SIZES: [f32; 4] = [40.0, 100.0, 200.0, 1000.0];
const HALF_THICKNESS: f32 = 0.5;
/// The middle of the top of the floor. The flat floor of the scene stays below it.
const TOP: Vec3 = Vec3::new(0.0, 40.0, 0.0);
/// In degrees.
const TILTS: [f32; 2] = [0.0, 10.0];
const STEPS: usize = 3600;
/// The steps in which the character lands.
const LANDING: usize = 20;
/// The margin is 0.01. A miss lowers the character by about 0.0027.
const GAPS: std::ops::RangeInclusive<f32> = 0.0095..=0.0125;

pub(super) fn shapes() -> [ColliderShape3D; 4] {
    [
        ColliderShape3D::Box {
            half_extents: CHARACTER_HALF_EXTENTS,
        },
        CAPSULE,
        ColliderShape3D::Sphere { radius: 0.5 },
        ColliderShape3D::Cylinder {
            radius: 0.25,
            height: 1.0,
        },
    ]
}

/// The distance from the center of a shape to its last point against `normal`.
pub(super) fn reach(shape: &ColliderShape3D, normal: Vec3) -> f32 {
    match *shape {
        ColliderShape3D::Box { half_extents } => half_extents.dot(normal.abs()),
        ColliderShape3D::Sphere { radius } => radius,
        ColliderShape3D::Capsule { radius, height } => {
            radius + (height / 2.0 - radius) * normal.y.abs()
        }
        ColliderShape3D::Cylinder { radius, height } => {
            radius * normal.with_y(0.0).length() + height / 2.0 * normal.y.abs()
        }
    }
}

fn one_box(world: &mut World, half_size: f32, tilt: f32) {
    let half_extents = Vec3::new(half_size, HALF_THICKNESS, half_size);
    let center = TOP - Quat::from_rotation_z(tilt) * Vec3::Y * HALF_THICKNESS;
    spawn_box(world, Quat::IDENTITY, center, half_extents, tilt);
}

/// A body whose two colliders meet in the middle of the floor.
fn two_parts(world: &mut World, half_size: f32, tilt: f32) {
    let floor = world.spawn();
    let rotation = Quat::from_rotation_z(tilt);
    world.insert_component(
        floor,
        Transform3D {
            position: TOP - rotation * Vec3::Y * HALF_THICKNESS,
            rotation,
            scale: Vec3::ONE,
        },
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
        world.insert_component(
            part,
            Transform3D::from_xyz(side * half_size / 2.0, 0.0, 0.0),
        );
        world.insert_component(
            part,
            Collider3D {
                shape: ColliderShape3D::Box {
                    half_extents: Vec3::new(half_size / 2.0, HALF_THICKNESS, half_size),
                },
                ..Default::default()
            },
        );
        set_parent(world, part, Some(floor), KeepTransform::Local).unwrap();
    }
}

/// The character walks through the middle of the floor in `turn`, or stands at its start.
fn assert_stays_on(floor: fn(&mut World, f32, f32), walks: bool, turn: Quat) {
    for shape in shapes() {
        for half_size in HALF_SIZES {
            for tilt in TILTS.map(f32::to_radians) {
                let normal = Quat::from_rotation_z(tilt) * Vec3::Y;
                let speed = (half_size / 100.0).min(WALK_SPEED);
                let across = turn * Vec3::X * -30.0 * speed;
                let height = (reach(&shape, normal) - across.dot(normal)) / normal.y + 0.03;
                let run = Run {
                    shape: shape.clone(),
                    start: turn.inverse() * (TOP + across) + Vec3::Y * height,
                    walk: if walks { speed } else { 0.0 },
                    gravity_on_floor: true,
                    steps: STEPS,
                    ..Run::default()
                };
                let trace = simulate(|world| floor(world, half_size, tilt), turn, run);
                for (index, step) in trace.iter().enumerate().skip(LANDING) {
                    let gap = (turn * step.position - TOP).dot(normal) - reach(&shape, normal);
                    assert!(
                        GAPS.contains(&gap) && step.on_floor,
                        "{shape:?} on a floor of half size {half_size} at {tilt} rad has a gap of \
                         {gap} in step {index} at {}",
                        step.position
                    );
                }
            }
        }
    }
}

#[test]
fn a_character_stands_on_a_wide_floor() {
    assert_stays_on(one_box, false, Quat::IDENTITY);
}

#[test]
fn a_character_walks_on_a_wide_floor() {
    assert_stays_on(one_box, true, Quat::IDENTITY);
}

#[test]
fn a_character_walks_diagonally_on_a_wide_floor() {
    assert_stays_on(one_box, true, Quat::from_rotation_y(FRAC_PI_4));
}

#[test]
fn a_character_walks_on_a_wide_floor_of_two_parts() {
    assert_stays_on(two_parts, true, Quat::IDENTITY);
}
