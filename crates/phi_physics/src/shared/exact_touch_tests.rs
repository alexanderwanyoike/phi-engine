//! A character that touches a surface at a distance of 0, or whose core does. The normal of parry
//! has no meaning there. The core of a capsule is its segment, and that of a sphere its center.

use super::dim::Vect;
use super::platform_scene::{Ride, EACH_GRAVITY, HALF_HEIGHT, MARGIN};
use super::wide_floor_tests::shapes;

/// Each float value near `value`.
fn near(value: f32) -> impl Iterator<Item = f32> {
    (-12..=12).map(move |step| f32::from_bits(value.to_bits().wrapping_add_signed(step)))
}

/// A ceiling at the margin holds the character at its place.
#[test]
fn a_character_that_cannot_move_up_has_a_floor_at_each_touch() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for half_width in [0.7, 4.0] {
                for (depth, x) in [(0.0, 0.0), (0.25, 0.0), (0.25, 0.0411), (0.5, 0.0)] {
                    for y in near(2.0 * HALF_HEIGHT - depth) {
                        let mut ride = Ride::with_no_platform();
                        ride.wall(Vect::ZERO, half_width, HALF_HEIGHT);
                        let ceiling = y + HALF_HEIGHT + MARGIN;
                        ride.wall(Vect::Y * (ceiling + 0.05), 3.0, 0.05);
                        let mut rider = ride.rider(&shape, gravity, x);
                        ride.transform(rider.entity).position.y = y;
                        ride.move_rider(&mut rider);
                        assert!(
                            rider.is_on_floor(),
                            "{shape:?} with gravity {gravity:?} at ({x}, {y}) has no floor"
                        );
                    }
                }
            }
        }
    }
}
