//! A platform or a moving wall pushes a character against another collider.

use super::character_scene::FIXED_DT;
use super::dim::Vect;
use super::platform_scene::{Gravity, Ride, EACH_GRAVITY, HALF_HEIGHT};
use super::wide_floor_tests::shapes;

/// A script finds a crushed character with the two flags.
#[test]
fn a_character_between_a_lift_and_a_ceiling_is_on_both() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for speed in [0.3, 1.0, 1.2, 3.0] {
                let ceiling = 3.0;
                let mut ride = Ride::new();
                ride.wall(Vect::Y * (ceiling + 0.05), 3.0, 0.05);
                let mut rider = ride.rider(&shape, gravity, 0.0);
                let mut crushed = 0;
                // The lift goes 0.3 into the character.
                while ride.place(&rider).y > -0.3 {
                    let was_crushed = ride.place(&rider).y < 0.0 && crushed > 0;
                    ride.step(&mut rider, Vect::Y * speed);
                    let on_both = rider.is_on_floor() && rider.movement.on_ceiling;
                    crushed += usize::from(on_both);
                    assert!(
                        on_both || !was_crushed,
                        "{shape:?} with gravity {gravity:?} and a lift at {speed} is on both for \
                         only {crushed} steps"
                    );
                    assert_eq!(rider.velocity, Vect::ZERO);
                }
                assert!(
                    crushed > 2,
                    "{shape:?} with gravity {gravity:?} is not on both"
                );
            }
        }
    }
}

#[test]
fn a_character_that_a_platform_carries_into_a_wall_is_on_the_wall() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            let mut ride = Ride::new();
            let wall = ride.wall(Vect::X * 3.0 + Vect::Y * 6.0, 1.0, 5.2);
            let mut rider = ride.rider(&shape, gravity, 0.0);
            ride.steps(&mut rider, 60, Vect::X * 3.0);
            let case = format!("{shape:?} with gravity {gravity:?}");
            assert!(rider.is_on_floor(), "{case} has no floor");
            assert!(rider.movement.wall_normal.is_some(), "{case} has no wall");
            let hits = &rider.movement.collisions;
            assert!(
                hits.iter().any(|hit| hit.entity == wall),
                "{case} has no hit"
            );
        }
    }
}

#[test]
fn a_moving_wall_pushes_a_character_that_walks_into_it() {
    for shape in shapes() {
        for walk in [0.0, 1.0] {
            let mut ride = Ride::with_no_platform();
            ride.wall(Vect::ZERO, 20.0, HALF_HEIGHT);
            // The kinematic body is a wall here. Its near side is at 2.
            ride.platform = ride.platform_at(Vect::X * 6.0 + Vect::Y * 1.02);
            let mut rider = ride.rider(&shape, Gravity::Always, 0.0);
            rider.walk = Some(walk);
            let speed = 2.0;
            for _ in 0..180 {
                ride.step(&mut rider, Vect::X * -speed);
                let wall = ride.transform(ride.platform).position.x - 4.0;
                let position = ride.transform(rider.entity).position;
                assert!(
                    position.x + 0.25 < wall + speed * FIXED_DT + 0.001,
                    "{shape:?} at {position} goes into a wall at {wall}"
                );
                assert!(rider.is_on_floor(), "{shape:?} has no floor at {position}");
            }
        }
    }
}
