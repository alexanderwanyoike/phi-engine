//! A character that touches a surface at a distance of 0, or whose core does. The normal of parry
//! has no meaning there. The core of a capsule is its segment, and that of a sphere its center.

use super::character_scene::{box_shape, tilt};
use super::dim::{rotate, Vect};
use super::platform_scene::{Gravity, Ride, EACH_GRAVITY, HALF_HEIGHT, MARGIN};
use super::wide_floor_tests::{reach, shapes};

/// Each float value near `value`.
fn near(value: f32) -> impl Iterator<Item = f32> {
    (-12..=12).map(move |step| f32::from_bits(value.to_bits().wrapping_add_signed(step)))
}

/// A ceiling at the margin holds the character at its place.
#[test]
fn a_character_that_cannot_move_up_has_a_floor_at_each_touch() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for (half_width, place) in [(0.7, 0.0), (4.0, 0.0), (200.0, 137.3), (1000.0, 710.7)] {
                for (depth, x) in [(0.0, 0.0), (0.25, 0.0), (0.25, 0.0411), (0.5, 0.0)] {
                    let x = place + x;
                    for y in near(2.0 * HALF_HEIGHT - depth) {
                        let mut ride = Ride::with_no_platform();
                        ride.wall(Vect::ZERO, half_width, HALF_HEIGHT);
                        let ceiling = y + HALF_HEIGHT + MARGIN;
                        ride.wall(Vect::X * x + Vect::Y * (ceiling + 0.05), 3.0, 0.05);
                        let mut rider = ride.rider(&shape, gravity, x);
                        ride.transform(rider.entity).position.y = y;
                        ride.move_rider(&mut rider);
                        assert!(
                            rider.is_on_floor(),
                            "{shape:?} with gravity {gravity:?} at ({x}, {y}) on a floor of {half_width} has no floor"
                        );
                    }
                }
            }
        }
    }
}

/// The angles are a wall and slopes that are steeper than the largest floor angle of 45 degrees.
#[test]
fn a_touch_of_a_steep_surface_is_not_a_floor() {
    for shape in shapes() {
        for angle in [50.0_f32, 60.0, 80.0, 90.0].map(f32::to_radians) {
            for angle in [angle, -angle] {
                let normal = rotate(tilt(angle), Vect::Y);
                for distance in near(HALF_HEIGHT + reach(&shape, normal)) {
                    let mut ride = Ride::with_no_platform();
                    let steep = ride.wall(Vect::ZERO, 4.0, HALF_HEIGHT);
                    ride.transform(steep).rotation = tilt(angle);
                    let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
                    ride.transform(rider.entity).position = normal * distance;
                    ride.move_rider(&mut rider);
                    assert_eq!(
                        rider.movement.floor_normal, None,
                        "{shape:?} at {distance} from a surface at {angle} rad has a floor"
                    );
                }
            }
        }
    }
}

/// The side of the box is at the side of the floor, and its foot is a little below the top.
#[test]
fn a_box_that_touches_the_side_of_a_ledge_has_no_floor() {
    for x in near(4.0 + 0.25) {
        for below in [0.001, 0.003, 0.0045] {
            let mut ride = Ride::with_no_platform();
            ride.wall(Vect::ZERO, 4.0, HALF_HEIGHT);
            let mut rider = ride.rider(&box_shape(0.25, HALF_HEIGHT), Gravity::Never, x);
            ride.transform(rider.entity).position.y = 2.0 * HALF_HEIGHT - below;
            ride.move_rider(&mut rider);
            assert_eq!(
                rider.movement.floor_normal, None,
                "a box at {x} that is {below} below the ledge has a floor"
            );
        }
    }
}
