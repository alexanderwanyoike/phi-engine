//! A platform that turns around its up axis carries the character along a circle.

use std::f32::consts::TAU;

use super::character_scene::FIXED_DT;
use super::platform_scene::{Ride, EACH_GRAVITY, MARGIN};
use super::wide_floor_tests::shapes;
use phi_core::{Quat, Vec3};

const STEPS_FOR_A_TURN: usize = 120;
const LIFT: f32 = 1.0;

#[test]
fn a_platform_that_turns_and_goes_up_carries_the_character_along_a_circle() {
    let turn = |step: usize| Quat::from_rotation_y(TAU * step as f32 / STEPS_FOR_A_TURN as f32);
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            let start = Vec3::new(2.0, 0.0, 0.0);
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, gravity, start.x);
            for step in 0..2 * STEPS_FOR_A_TURN {
                ride.move_rider(&mut rider);
                let platform = ride.platform;
                let transform = ride.transform(platform);
                // The character is one step behind the platform.
                let expected = turn(step) * start + Vec3::Y * MARGIN;
                transform.rotation = turn(step + 1);
                transform.position.y += LIFT * FIXED_DT;
                ride.end_step();
                let place = ride.place(&rider);
                let case = format!(
                    "{shape:?} with gravity {gravity:?} is at {place} and not {expected} in step \
                     {step}"
                );
                assert!((place.x - expected.x).abs() < 0.001, "{case}");
                assert!((place.z - expected.z).abs() < 0.001, "{case}");
                assert!(step == 0 || (place.y - expected.y).abs() < 0.001, "{case}");
            }
        }
    }
}
