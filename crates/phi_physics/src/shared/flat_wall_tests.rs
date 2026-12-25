//! A character at a flat wall and on a flat floor.

use phi_scene::MotionMode;

use super::dim::Vect;
use super::platform_scene::{Gravity, Ride, HALF_HEIGHT, MARGIN};
use super::wide_floor_tests::{reach, shapes};

const FRONT: f32 = 2.0;

fn wall(half_height: f32) -> Ride {
    let mut ride = Ride::with_no_platform();
    let center = Vect::X * (FRONT + 1.0) + Vect::Y * (HALF_HEIGHT + half_height);
    ride.wall(center, 1.0, half_height);
    ride
}

/// The cast ignores an approach of less than 1e-6 of the way. The approach here is a little
/// smaller, so it is the largest error of one move.
#[test]
fn a_fast_move_nearly_along_a_wall_stays_at_the_margin() {
    const LENGTH: f32 = 100.0;
    const APPROACH: f32 = 0.9e-6;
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
