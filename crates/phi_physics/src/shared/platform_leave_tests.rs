//! A character that leaves a platform gets the velocity of the platform one time, as in Godot.

use super::dim::Vect;
use super::platform_scene::{assert_near, Gravity, Ride, EACH_GRAVITY, HALF_HEIGHT};
use super::wide_floor_tests::shapes;

const SPEED: f32 = 3.0;
const JUMP: f32 = 6.0;

#[test]
fn a_jump_adds_the_velocity_of_the_platform_one_time() {
    for shape in shapes() {
        for (x, y) in [
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (-1.0, 1.0),
        ] {
            let speed = (Vect::X * x + Vect::Y * y) * SPEED;
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
            ride.steps(&mut rider, 30, speed);
            rider.velocity = Vect::Y * JUMP;
            for _ in 0..3 {
                ride.step(&mut rider, speed);
                let case = format!("a jump of {shape:?} from a platform at {speed}");
                assert!(!rider.is_on_floor(), "{case} has a floor");
                assert_near(rider.velocity, speed + Vect::Y * JUMP, &case);
            }
        }
    }
}

#[test]
fn a_walk_over_the_edge_adds_the_velocity_of_the_platform_one_time() {
    for shape in shapes() {
        for speed in [Vect::X * -SPEED, Vect::Y * -SPEED] {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, Gravity::Never, 3.8);
            ride.step(&mut rider, speed);
            rider.velocity = Vect::X * 2.0;
            while rider.is_on_floor() {
                assert_near(rider.velocity, Vect::X * 2.0, "a walk on the platform");
                ride.step(&mut rider, speed);
            }
            ride.step(&mut rider, speed);
            let case = format!("a walk of {shape:?} from a platform at {speed}");
            assert_near(rider.velocity, Vect::X * 2.0 + speed, &case);
        }
    }
}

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

/// Godot adds the velocity only when the move ends with no floor and no wall.
#[test]
fn a_jump_against_a_wall_adds_no_velocity() {
    for shape in shapes() {
        let mut ride = Ride::new();
        ride.wall(Vect::X * 3.0 + Vect::Y * 6.0, 1.0, 5.2);
        let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
        ride.steps(&mut rider, 60, Vect::X * SPEED);
        rider.velocity = Vect::X * 2.0 + Vect::Y * JUMP;
        ride.step(&mut rider, Vect::X * SPEED);
        let case = format!("a jump of {shape:?} against a wall");
        assert!(rider.movement.wall_normal.is_some(), "{case} has no wall");
        assert_near(rider.velocity, Vect::Y * JUMP, &case);
    }
}
