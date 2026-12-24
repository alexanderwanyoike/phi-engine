//! A platform and its character below parents, and in each entity order.

use phi_core::Entity;
use phi_scene::{set_parent, KeepTransform};

use super::character_scene::FIXED_DT;
use super::dim::{Transform, Vect};
use super::platform_scene::{assert_near, Gravity, Ride, Rider, EACH_GRAVITY, MARGIN};
use super::wide_floor_tests::shapes;

const SPEED: f32 = 3.0;
const ONE_STEP: f32 = SPEED * FIXED_DT;

fn parent(ride: &mut Ride, child: Entity, transform: Transform) -> Entity {
    let parent = ride.world.spawn();
    ride.world.insert_component(parent, transform);
    set_parent(&mut ride.world, child, Some(parent), KeepTransform::Local).unwrap();
    parent
}

#[test]
fn a_platform_below_a_moving_parent_carries_the_character() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            for speed in [Vect::X * SPEED, Vect::Y * SPEED, Vect::Y * -SPEED] {
                let mut ride = Ride::new();
                let platform = ride.platform;
                let mover = parent(&mut ride, platform, Transform::default());
                let mut rider = ride.rider(&shape, gravity, 0.0);
                for step in 0..60 {
                    ride.move_rider(&mut rider);
                    ride.transform(mover).position += speed * FIXED_DT;
                    ride.end_step();
                    let place = ride.place(&rider) - ride.transform(mover).position;
                    let case = format!("{shape:?} with gravity {gravity:?} is at {place}");
                    assert!(place.x.abs() < ONE_STEP + 0.002, "{case}");
                    assert!(step == 0 || (place.y - MARGIN).abs() < 0.001, "{case}");
                }
            }
        }
    }
}

#[test]
fn a_platform_carries_a_character_below_a_parent_with_a_scale() {
    for shape in shapes() {
        let mut ride = Ride::new();
        let mut rider = ride.rider(&shape, Gravity::Always, 0.0);
        let offset = Vect::X * -7.0 + Vect::Y * 3.0;
        let twice = Transform {
            position: offset,
            scale: Vect::ONE * 2.0,
            ..Default::default()
        };
        parent(&mut ride, rider.entity, twice);
        // The character has twice its height, so its center is 1 above the platform.
        let start = Vect::Y * (1.5 + MARGIN);
        ride.transform(rider.entity).position = (start - offset) / 2.0;
        ride.physics.prepare_queries(&ride.world);
        let speed = Vect::X * SPEED + Vect::Y * SPEED;
        ride.steps(&mut rider, 60, speed);
        let position = ride.transform(rider.entity).position * 2.0 + offset;
        let place = position - ride.transform(ride.platform).position;
        let case = format!("{shape:?} below a parent with a scale of 2");
        assert_near(place, start - Vect::X * ONE_STEP, &case);
        rider.velocity = Vect::Y * 6.0;
        rider.gravity = Gravity::Never;
        ride.step(&mut rider, speed);
        assert_near(rider.velocity, speed + Vect::Y * 6.0, &case);
    }
}

#[test]
fn a_platform_carries_its_own_child() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, gravity, 0.0);
            let platform = ride.platform;
            set_parent(
                &mut ride.world,
                rider.entity,
                Some(platform),
                KeepTransform::Local,
            )
            .unwrap();
            ride.physics.prepare_queries(&ride.world);
            ride.steps(&mut rider, 60, Vect::X * SPEED + Vect::Y * SPEED);
            let place = ride.transform(rider.entity).position - Vect::Y;
            let case = format!("{shape:?} with gravity {gravity:?} below its platform");
            assert_near(place, Vect::Y * MARGIN - Vect::X * ONE_STEP, &case);
        }
    }
}

/// The character moves with the platform of the last step, so the order has no effect.
#[test]
fn the_order_of_the_entities_and_the_scripts_has_no_effect() {
    for shape in shapes() {
        for gravity in EACH_GRAVITY {
            let run = |character_first: bool, platform_script_first: bool| {
                let (mut ride, mut rider): (Ride, Rider);
                if character_first {
                    ride = Ride::with_no_platform();
                    rider = ride.rider(&shape, gravity, 0.0);
                    ride.platform = ride.platform_at(Vect::ZERO);
                    ride.physics.prepare_queries(&ride.world);
                } else {
                    ride = Ride::new();
                    rider = ride.rider(&shape, gravity, 0.0);
                }
                let mut positions = Vec::new();
                for step in 0..120 {
                    let time = step as f32 * FIXED_DT;
                    let speed = Vect::X * (3.0 * time).sin() + Vect::Y * (2.0 * time).cos();
                    let platform = ride.platform;
                    if platform_script_first {
                        ride.transform(platform).position += speed * FIXED_DT;
                        ride.move_rider(&mut rider);
                    } else {
                        ride.move_rider(&mut rider);
                        ride.transform(platform).position += speed * FIXED_DT;
                    }
                    ride.end_step();
                    positions.push(ride.transform(rider.entity).position);
                }
                positions
            };
            let first = run(false, false);
            for (character_first, script_first) in [(true, false), (false, true), (true, true)] {
                assert_eq!(first, run(character_first, script_first), "{shape:?}");
            }
        }
    }
}
