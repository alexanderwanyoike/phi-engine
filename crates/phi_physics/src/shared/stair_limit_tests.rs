//! A step that the character cannot take is a wall.

use super::dim::{ColliderShape, Vect};
use super::platform_scene::{Gravity, Ride, HALF_HEIGHT, MARGIN};
use super::stair_scene::{climber, floor, stairs, EDGE, FLOOR};
use super::wide_floor_tests::shapes;

/// A round end can go up and down at the edge by less than this.
const EDGE_SLIDE: f32 = 0.01;

fn assert_is_a_wall(case: &str, build: impl Fn(&mut Ride, &ColliderShape)) {
    for shape in shapes() {
        for gravity in [Gravity::InAir, Gravity::Always] {
            for walk in [0.5, 1.0, 3.0] {
                let mut ride = floor();
                build(&mut ride, &shape);
                let mut rider = climber(&mut ride, &shape, gravity, walk, 0.0);
                for _ in 0..(1.0 / walk * 60.0) as usize {
                    ride.move_rider(&mut rider);
                }
                let place = ride.transform(rider.entity).position;
                for index in 0..60 {
                    ride.move_rider(&mut rider);
                    let position = ride.transform(rider.entity).position;
                    assert!(
                        rider.movement.wall_normal.is_some()
                            && rider.is_on_floor()
                            && rider.velocity.x.abs() < 0.001,
                        "{shape:?} at {walk} with gravity {gravity:?} has no wall at {case} in \
                         step {index}: {:?}",
                        rider.movement
                    );
                    assert!(
                        (position - place).length() < EDGE_SLIDE
                            && position.y < FLOOR + HALF_HEIGHT + MARGIN + 2.0 * EDGE_SLIDE,
                        "{shape:?} at {walk} with gravity {gravity:?} moves from {place} to \
                         {position} at {case}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_step_below_a_low_ceiling_is_a_wall() {
    assert_is_a_wall("a low ceiling", |ride, _| {
        stairs(ride, 1, 0.2);
        ride.wall(Vect::Y * (FLOOR + 1.15 + 0.5), 20.0, 0.5);
    });
}

#[test]
fn a_step_above_the_step_limit_is_a_wall() {
    assert_is_a_wall("a high step", |ride, _| {
        stairs(ride, 1, 0.35);
    });
}

#[test]
fn a_ledge_with_no_place_for_the_character_is_a_wall() {
    assert_is_a_wall("a narrow ledge", |ride, shape| {
        stairs(ride, 1, 0.2);
        // A large round shape touches the edge of the ledge below its widest part.
        let is_ball = format!("{shape:?}").contains("{ radius: 0.5 }");
        let depth = if is_ball { 0.15 } else { 0.05 };
        ride.wall(Vect::X * (EDGE + depth + 5.0) + Vect::Y * 2.0, 5.0, 2.0);
    });
}
