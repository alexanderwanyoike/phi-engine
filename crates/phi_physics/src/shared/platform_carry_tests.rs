//! A platform carries the character that stands on it.

use phi_scene::{set_parent, KeepTransform};

use super::character_scene::{tilt, FIXED_DT};
use super::dim::{Collider, Vect};
use super::platform_scene::{assert_near, Gravity, Ride, EACH_GRAVITY, HALF_HEIGHT, MARGIN};
use super::wide_floor_tests::shapes;

const SPEED: f32 = 3.0;
/// Rapier knows the speed of a kinematic body only after its first step.
const ONE_STEP: f32 = SPEED * FIXED_DT;

#[test]
fn a_character_keeps_its_place_on_a_platform() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for walk in [0.0, 1.0] {
                for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0)] {
                    let speed = (Vect::X * x + Vect::Y * y) * SPEED;
                    let mut ride = Ride::new();
                    let mut rider = ride.rider(&shape, gravity, 0.0);
                    rider.walk = Some(walk);
                    for step in 0..120 {
                        ride.step(&mut rider, speed);
                        let place = ride.place(&rider);
                        let walked = walk * (step + 1) as f32 * FIXED_DT;
                        let case = format!(
                            "{shape:?} with gravity {gravity:?} and a walk of {walk} on a platform \
                             at {speed} is at {place} after step {step}"
                        );
                        assert!((place.x - walked).abs() < ONE_STEP + 0.002, "{case}");
                        if step > 0 {
                            assert!((place.y - MARGIN).abs() < 0.001, "{case}");
                            assert!(rider.is_on_floor(), "{case}, with no floor");
                            assert_eq!(rider.velocity, Vect::X * walk, "{case}");
                        }
                    }
                }
            }
        }
    }
}

/// A lift that turns back goes away by two steps in one step. The ground snap of 0.1 must reach it.
const TURN_SPEED: f32 = 2.0;

#[test]
fn a_platform_that_stops_or_turns_back_does_not_leave_the_character() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for direction in [Vect::X, Vect::Y] {
                let mut ride = Ride::new();
                let mut rider = ride.rider(&shape, gravity, 0.0);
                for (part, speed) in [TURN_SPEED, 0.0, TURN_SPEED, -TURN_SPEED, TURN_SPEED, 0.0]
                    .into_iter()
                    .enumerate()
                {
                    for step in 0..20 {
                        ride.step(&mut rider, direction * speed);
                        let place = ride.place(&rider);
                        let case = format!(
                            "{shape:?} with gravity {gravity:?} on a platform that moves along \
                             {direction} is at {place} in step {step} of part {part}"
                        );
                        assert!(rider.is_on_floor(), "{case}, with no floor");
                        assert_eq!(rider.velocity, Vect::ZERO, "{case}");
                        assert!(place.x.abs() < TURN_SPEED * FIXED_DT + 0.002, "{case}");
                        assert!(
                            (place.y - MARGIN).abs() < 2.0 * TURN_SPEED * FIXED_DT + 0.002,
                            "{case}"
                        );
                        if step > 1 {
                            assert!((place.y - MARGIN).abs() < 0.001, "{case}");
                        }
                    }
                }
                assert!(ride.place(&rider).x.abs() < 0.002);
            }
        }
    }
}

#[test]
fn a_platform_that_rocks_carries_the_character() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, gravity, 2.0);
            for step in 0..360 {
                ride.move_rider(&mut rider);
                let angle = 0.3 * ((step + 1) as f32 * FIXED_DT * 2.0).sin();
                let platform = ride.platform;
                ride.transform(platform).rotation = tilt(angle);
                ride.end_step();
                let place = ride.place(&rider);
                let case = format!(
                    "{shape:?} with gravity {gravity:?} is at {place} at an angle of {angle}"
                );
                assert!(step == 0 || rider.is_on_floor(), "{case}, with no floor");
                assert!((place.x - 2.0).abs() < 0.3, "{case}");
            }
        }
    }
}

#[test]
fn a_wall_stops_a_character_that_a_platform_carries() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for rise in [0.0, 1.0] {
                let mut ride = Ride::new();
                ride.wall(Vect::X * 3.0 + Vect::Y * 11.0, 1.0, 10.2);
                let mut rider = ride.rider(&shape, gravity, 0.0);
                for _ in 0..90 {
                    ride.step(&mut rider, Vect::X * SPEED + Vect::Y * rise);
                    let position = ride.transform(rider.entity).position;
                    let place = ride.place(&rider);
                    let case = format!("{shape:?} with gravity {gravity:?} goes to {position}");
                    assert!(position.x < 2.0 - 0.25, "{case}");
                    assert!((place.y - MARGIN).abs() < 0.02, "{case}, {place}");
                }
                assert!(ride.transform(rider.entity).position.x > 1.4);
            }
        }
    }
}

/// The ceiling is thin, and the platform goes through it and through the character.
#[test]
fn a_ceiling_stops_a_character_on_a_lift() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for speed in [1.0, SPEED] {
                let ceiling = 3.0;
                let mut ride = Ride::new();
                ride.wall(Vect::Y * (ceiling + 0.05), 3.0, 0.05);
                let mut rider = ride.rider(&shape, gravity, 0.0);
                for _ in 0..240 {
                    ride.step(&mut rider, Vect::Y * speed);
                    let position = ride.transform(rider.entity).position;
                    assert!(
                        position.y + HALF_HEIGHT < ceiling,
                        "{shape:?} with gravity {gravity:?} goes to {position}"
                    );
                }
            }
        }
    }
}

#[test]
fn two_characters_keep_their_places_on_one_platform() {
    for shape in shapes() {
        for speed in [Vect::X, -Vect::X, Vect::Y, -Vect::Y].map(|axis| axis * SPEED) {
            let mut ride = Ride::new();
            let mut riders = [-0.6, 0.6].map(|x| ride.rider(&shape, Gravity::Always, x));
            for _ in 0..120 {
                for rider in &mut riders {
                    ride.move_rider(rider);
                }
                let platform = ride.platform;
                ride.transform(platform).position += speed * FIXED_DT;
                ride.end_step();
            }
            for (rider, x) in riders.iter().zip([-0.6, 0.6]) {
                let place = ride.place(rider);
                assert!(
                    (place.x - x).abs() < ONE_STEP + 0.002 && (place.y - MARGIN).abs() < 0.001,
                    "{shape:?} on a platform at {speed} goes from {x} to {place}"
                );
            }
        }
    }
}

#[test]
fn a_second_move_in_one_step_has_no_second_carry() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, gravity, 0.0);
            for _ in 0..60 {
                ride.move_rider(&mut rider);
                ride.step(&mut rider, Vect::X * SPEED);
            }
            let place = ride.place(&rider);
            assert!(
                place.x.abs() < ONE_STEP + 0.002,
                "{shape:?} with gravity {gravity:?} goes to {place}"
            );
        }
    }
}

#[test]
fn a_character_that_lands_on_a_platform_keeps_its_place() {
    for shape in shapes() {
        for speed in [Vect::X * SPEED, Vect::Y * SPEED, Vect::Y * -SPEED] {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, Gravity::InAir, 0.0);
            ride.transform(rider.entity).position.y += 1.0;
            let mut landing = None;
            for step in 0..120 {
                ride.step(&mut rider, speed);
                let place = ride.place(&rider);
                let case = format!("{shape:?} on a platform at {speed} is at {place} in {step}");
                let Some(first) = landing else {
                    landing = rider.is_on_floor().then_some((step, place.x));
                    continue;
                };
                assert!(rider.is_on_floor(), "{case}, with no floor");
                assert_eq!(rider.velocity, Vect::ZERO, "{case}");
                assert!((place.x - first.1).abs() < 0.001, "{case}");
                if step > first.0 + 1 {
                    assert!((place.y - MARGIN).abs() < 0.001, "{case}");
                }
            }
            assert!(landing.is_some(), "{shape:?} does not land at {speed}");
        }
    }
}

/// The sum of the two wall normals is a floor, as in `valley_tests.rs`.
#[test]
fn a_platform_with_a_v_of_two_steep_slopes_carries_the_character() {
    let angle = std::f32::consts::FRAC_PI_3;
    let (sin, cos) = angle.sin_cos();
    for shape in shapes() {
        for speed in [Vect::X * SPEED, Vect::Y * SPEED, Vect::Y * -SPEED] {
            let mut ride = Ride::new();
            let platform = ride.platform;
            ride.world.remove_component::<Collider>(platform);
            for side in [-1.0, 1.0] {
                let along = Vect::X * side * cos + Vect::Y * sin;
                let normal = Vect::X * -side * sin + Vect::Y * cos;
                let slope = ride.wall(along * 3.0 - normal * 0.5, 3.0, 0.5);
                ride.transform(slope).rotation = tilt(side * angle);
                set_parent(&mut ride.world, slope, Some(platform), KeepTransform::Local).unwrap();
            }
            let mut rider = ride.rider(&shape, Gravity::InAir, 0.0);
            ride.transform(rider.entity).position.y = 1.5;
            ride.physics.prepare_queries(&ride.world);
            ride.steps(&mut rider, 60, Vect::ZERO);
            assert!(rider.is_on_floor(), "{shape:?} does not stand in the V");
            let start = ride.place(&rider);
            for step in 0..60 {
                ride.step(&mut rider, speed);
                let place = ride.place(&rider);
                let case = format!(
                    "{shape:?} in a V at {speed} goes from {start} to {place} in step {step}"
                );
                assert!(rider.is_on_floor(), "{case}, with no floor");
                assert!((place - start).length() < ONE_STEP + 0.002, "{case}");
            }
            rider.velocity = Vect::Y * 6.0;
            rider.gravity = Gravity::Never;
            ride.step(&mut rider, speed);
            assert_near(rider.velocity, speed + Vect::Y * 6.0, "a jump from the V");
        }
    }
}
