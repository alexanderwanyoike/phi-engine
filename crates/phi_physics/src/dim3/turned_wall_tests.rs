//! A 3D character walks on the ground into a wall, which can be turned against the axes. The normal
//! comes from the face of the turned wall, so the character goes along the wall only by its walk.

use phi_core::{Quat, Vec3};

use super::platform_scene::{Gravity, Ride, Rider, HALF_HEIGHT, MARGIN};
use super::wide_floor_tests::{reach, shapes};

const SPEED: f32 = 3.0;
const FRONT: f32 = 2.0;
const STEPS: usize = 600;
const MAX_ERROR: f32 = 0.001;

/// The wall is in the direction `turn * Vec3::X`.
fn wall(turn: Quat) -> Ride {
    let mut ride = Ride::with_no_platform();
    ride.wall(Vec3::ZERO, 20.0, HALF_HEIGHT);
    let wall = ride.wall(turn * Vec3::X * (FRONT + 4.0) + Vec3::Y * 1.5, 4.0, 1.0);
    ride.transform(wall).rotation = turn;
    ride
}

fn walk(ride: &mut Ride, rider: &mut Rider, velocity: Vec3) {
    rider.velocity = velocity.with_y(rider.velocity.y);
    ride.move_rider(rider);
}

#[test]
fn a_character_that_pushes_a_turned_wall_does_not_drift() {
    for shape in shapes() {
        for gravity in [Gravity::InAir, Gravity::Always] {
            for angle in [0.1_f32, 0.2, 0.5, 30.0, 45.0] {
                let turn = Quat::from_rotation_y(angle.to_radians());
                let side = turn * Vec3::Z;
                let mut ride = wall(turn);
                let mut rider = ride.rider(&shape, gravity, 0.0);
                for index in 0..STEPS {
                    let along = side * rider.velocity.dot(side);
                    walk(&mut ride, &mut rider, turn * Vec3::X * SPEED + along);
                    let drift = rider.movement.position.dot(side);
                    assert!(
                        drift.abs() < MAX_ERROR,
                        "{shape:?} with gravity {gravity:?} has a drift of {drift} along a wall \
                         of {angle} degrees in step {index}"
                    );
                }
                assert!(
                    rider.movement.wall_normal.is_some(),
                    "{shape:?} is not at the wall"
                );
            }
        }
    }
}

#[test]
fn a_walk_nearly_straight_into_a_wall_keeps_its_way_along_the_wall() {
    for shape in shapes() {
        for turned in [0.0_f32, 30.0] {
            for angle in [0.1_f32, 0.25, 0.5] {
                let turn = Quat::from_rotation_y(turned.to_radians());
                let mut ride = wall(turn);
                let mut rider = ride.rider(&shape, Gravity::InAir, 0.0);
                let to_wall = FRONT - reach(&shape, Vec3::X) - MARGIN;
                ride.transform(rider.entity).position += turn * Vec3::X * to_wall;
                let direction = turn * Quat::from_rotation_y(-angle.to_radians()) * Vec3::X;
                for _ in 0..STEPS {
                    walk(&mut ride, &mut rider, direction * SPEED);
                }
                let side = turn * Vec3::Z;
                let way = rider.movement.position.dot(side);
                let expected = direction.dot(side) * SPEED * ride.dt * STEPS as f32;
                assert!(
                    (way - expected).abs() < MAX_ERROR,
                    "{shape:?} goes {way} and not {expected} at {angle} degrees along a wall of \
                     {turned} degrees"
                );
            }
        }
    }
}
