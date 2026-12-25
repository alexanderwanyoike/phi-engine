//! A character that walks into a corner with a step does not shake between two places.

use phi_core::{Quat, Vec3};
use phi_scene::ColliderShape3D;

use super::platform_scene::{Gravity, Ride, HALF_HEIGHT};
use super::stair_scene::{climber, floor, stairs, EDGE, FLOOR};
use super::wide_floor_tests::shapes;

/// The side of the corner is this far from the start of the character.
const SIDE: f32 = 0.6;
/// A shorter move is not a part of a shake.
const SHORT: f32 = 0.001;

/// A box of 10 units with its front at `front`, which looks along `-forward`.
fn block(ride: &mut Ride, front: Vec3, forward: Vec3, height: f32) {
    let center = front + forward * 5.0 + Vec3::Y * (FLOOR + height / 2.0);
    let entity = ride.wall(center, 5.0, height / 2.0);
    ride.transform(entity).rotation = Quat::from_rotation_arc(Vec3::X, forward);
}

/// The number of times that the character turns back along an axis.
fn turns_back(places: &[Vec3]) -> usize {
    let moves: Vec<Vec3> = places.windows(2).map(|pair| pair[1] - pair[0]).collect();
    (0..3)
        .map(|axis| {
            let ways: Vec<f32> = moves
                .iter()
                .map(|way| way[axis])
                .filter(|way| way.abs() > SHORT)
                .collect();
            ways.windows(2)
                .filter(|pair| pair[0] * pair[1] < 0.0)
                .count()
        })
        .sum()
}

/// Without the correct step rule, a character in these corners turned back up to 473 times.
const MOST_TURNS: usize = 10;

fn walk_into(case: &str, is_at_end: impl Fn(Vec3) -> bool, build: impl Fn(&mut Ride)) {
    for shape in shapes() {
        let has_round_end = matches!(
            shape,
            ColliderShape3D::Sphere { .. } | ColliderShape3D::Capsule { .. }
        );
        // With gravity in each step, a slow round end creeps up the edge as on a steep slope.
        let gravities = if has_round_end {
            &[Gravity::InAir][..]
        } else {
            &[Gravity::InAir, Gravity::Always][..]
        };
        for gravity in gravities {
            for speed in [0.5, 1.0, 3.0] {
                for angle in [0.0_f32, 30.0, 45.0, 60.0] {
                    let mut ride = floor();
                    stairs(&mut ride, 1, 0.2);
                    build(&mut ride);
                    let direction = Quat::from_rotation_y(-angle.to_radians()) * Vec3::X;
                    let mut rider = climber(&mut ride, &shape, *gravity, speed * direction.x, 0.0);
                    let mut places = Vec::new();
                    for _ in 0..(3.0 / speed * 60.0) as usize {
                        rider.velocity.z = speed * direction.z;
                        ride.move_rider(&mut rider);
                        places.push(ride.transform(rider.entity).position);
                    }
                    let end = places[places.len() - 1];
                    let turns = turns_back(&places);
                    assert!(
                        turns < MOST_TURNS && is_at_end(end),
                        "{shape:?} at {speed} and {angle} degrees with gravity {gravity:?} turns \
                         back {turns} times and ends at {end} in {case}"
                    );
                }
            }
        }
    }
}

fn is_on_the_step(end: Vec3) -> bool {
    end.x > EDGE && end.y > FLOOR + HALF_HEIGHT + 0.19
}

#[test]
fn a_character_takes_a_step_beside_a_wall() {
    walk_into("a step beside a wall", is_on_the_step, |ride| {
        block(ride, Vec3::Z * SIDE, Vec3::Z, 3.0);
    });
}

#[test]
fn a_character_takes_two_steps_in_a_corner() {
    walk_into("two steps", is_on_the_step, |ride| {
        block(ride, Vec3::Z * SIDE, Vec3::Z, 0.2);
    });
}

#[test]
fn a_character_does_not_shake_in_a_v_of_a_step_and_a_wall() {
    for angle in [30.0_f32, 45.0] {
        let forward = Quat::from_rotation_y(angle.to_radians()) * Vec3::Z;
        walk_into(
            "a V of a step and a wall",
            |_| true,
            |ride| {
                block(ride, Vec3::new(EDGE, 0.0, SIDE), forward, 3.0);
            },
        );
    }
}

#[test]
fn a_character_does_not_shake_at_a_ledge_in_a_corner() {
    let is_at_the_foot = |end: Vec3| end.x < EDGE && end.y < FLOOR + HALF_HEIGHT + 0.03;
    walk_into("a ledge in a corner", is_at_the_foot, |ride| {
        block(ride, Vec3::X * (EDGE + 0.05), Vec3::X, 3.0);
        block(ride, Vec3::Z * SIDE, Vec3::Z, 3.0);
    });
}

#[test]
fn a_ledge_before_a_turned_wall_is_a_wall() {
    for shape in shapes() {
        for angle in [2.0_f32, 4.0, 10.0] {
            let mut ride = floor();
            stairs(&mut ride, 1, 0.2);
            let forward = Quat::from_rotation_y(angle.to_radians()) * Vec3::X;
            // A sphere touches the edge of the ledge below its widest part.
            let is_ball = matches!(shape, ColliderShape3D::Sphere { .. });
            let depth = if is_ball { 0.15 } else { 0.05 };
            block(&mut ride, Vec3::X * (EDGE + depth), forward, 3.0);
            let mut rider = climber(&mut ride, &shape, Gravity::InAir, 3.0, 0.0);
            for index in 0..60 {
                rider.velocity.z = 0.0;
                ride.move_rider(&mut rider);
                let movement = &rider.movement;
                assert!(
                    index < 12 || (movement.wall_normal.is_some() && movement.position.x < EDGE),
                    "{shape:?} at a wall of {angle} degrees has no wall in step {index}: \
                     {movement:?}"
                );
            }
        }
    }
}
