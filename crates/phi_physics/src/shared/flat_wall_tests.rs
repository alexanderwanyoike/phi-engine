//! The normal of a flat wall or floor has no error, so a character does not drift.

use phi_scene::MotionMode;

use super::character_scene::tilt;
use super::dim::{rotate, Vect};
use super::margin_cast::MIN_CLOSING;
use super::platform_scene::{Gravity, Ride, HALF_HEIGHT, MARGIN};
use super::wide_floor_tests::{reach, shapes};

const SPEED: f32 = 3.0;
const FRONT: f32 = 2.0;
const NORMAL_ERROR: f32 = 1.0e-6;

fn wall(half_height: f32) -> Ride {
    let mut ride = Ride::with_no_platform();
    let center = Vect::X * (FRONT + 1.0) + Vect::Y * (HALF_HEIGHT + half_height);
    ride.wall(center, 1.0, half_height);
    ride
}

/// The approach is a little below the limit of the cast, so this is the largest error of one move.
#[test]
fn a_fast_move_nearly_along_a_wall_stays_at_the_margin() {
    const LENGTH: f32 = 100.0;
    const APPROACH: f32 = 0.9 * MIN_CLOSING;
    for shape in shapes() {
        let mut ride = wall(LENGTH);
        let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
        rider.settings.motion_mode = MotionMode::Floating;
        let start = Vect::X * (FRONT - reach(&shape, Vect::X) - MARGIN);
        ride.transform(rider.entity).position = start + Vect::Y * LENGTH / 2.0;
        rider.velocity = (Vect::Y + Vect::X * APPROACH) * LENGTH / ride.dt;
        ride.move_rider(&mut rider);
        let way = rider.movement.position - start;
        assert!(
            way.x < 0.01 * MARGIN && way.y > 1.49 * LENGTH,
            "{shape:?} moves by {way}"
        );
    }
}

#[test]
fn a_character_that_pushes_a_wall_for_a_minute_does_not_drift() {
    for shape in shapes() {
        for gravity in [Gravity::InAir, Gravity::Always] {
            let mut ride = wall(1.0);
            ride.wall(Vect::ZERO, 20.0, HALF_HEIGHT);
            let mut rider = ride.rider(&shape, gravity, 0.0);
            rider.walk = Some(SPEED);
            for index in 0..3600 {
                ride.move_rider(&mut rider);
                let position = rider.movement.position;
                let drift = position - Vect::X * position.x - Vect::Y * position.y;
                let normal = rider.movement.wall_normal.unwrap_or(-Vect::X);
                assert!(
                    drift.length() < 0.001 && normal.abs_diff_eq(-Vect::X, NORMAL_ERROR),
                    "{shape:?} with gravity {gravity:?} has a drift of {drift} from the normal \
                     {normal} in step {index}"
                );
            }
            assert!(
                rider.movement.wall_normal.is_some(),
                "{shape:?} is not at the wall"
            );
        }
    }
}

#[test]
fn the_normal_of_a_flat_floor_has_no_error() {
    for shape in shapes() {
        for angle in [0.0_f32, 0.2, 10.0].map(f32::to_radians) {
            let mut ride = Ride::with_no_platform();
            let floor = ride.wall(Vect::ZERO, 20.0, HALF_HEIGHT);
            ride.transform(floor).rotation = tilt(angle);
            let up = rotate(tilt(angle), Vect::Y);
            let mut rider = ride.rider(&shape, Gravity::InAir, 0.0);
            let height = HALF_HEIGHT + reach(&shape, up) + MARGIN;
            ride.transform(rider.entity).position = up * height;
            for index in 0..60 {
                rider.walk = (index >= 30).then_some(SPEED);
                ride.move_rider(&mut rider);
                let normal = rider.movement.floor_normal.unwrap();
                assert!(
                    normal.abs_diff_eq(up, NORMAL_ERROR),
                    "{shape:?} has the floor {normal} and not {up} in step {index}"
                );
            }
        }
    }
}
