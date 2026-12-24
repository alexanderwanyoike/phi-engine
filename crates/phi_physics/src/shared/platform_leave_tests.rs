//! A character that leaves a platform gets the velocity of the platform one time, as in Godot.

use super::dim::Vect;
use super::platform_scene::{assert_near, Ride, EACH_GRAVITY, HALF_HEIGHT};
use super::wide_floor_tests::shapes;

#[test]
fn a_walk_from_the_platform_to_the_ground_or_another_platform_adds_no_velocity() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for on_a_platform in [false, true] {
                let mut ride = Ride::new();
                let beside = Vect::X * 4.5 - Vect::Y * 0.02;
                if on_a_platform {
                    ride.platform_at(beside);
                } else {
                    ride.wall(beside, 4.0, HALF_HEIGHT);
                }
                let mut rider = ride.rider(&shape, gravity, 0.0);
                rider.walk = Some(2.0);
                for step in 0..180 {
                    ride.step(&mut rider, Vect::X * -1.0);
                    let case = format!("{shape:?} with gravity {gravity:?} in step {step}");
                    assert!(rider.is_on_floor(), "{case} has no floor");
                    assert_near(rider.velocity, Vect::X * 2.0, &case);
                }
                let place = ride.place(&rider);
                assert!(
                    place.x > 5.0,
                    "{shape:?} with gravity {gravity:?} is at {place} on the platform"
                );
            }
        }
    }
}
