//! A character that has no platform any more gets no motion and no velocity of it.

use phi_scene::{Body, BodyKind, MotionMode};

use super::character_scene::FIXED_DT;
use super::dim::{Collider, PhysicsTeleport, Vect};
use super::platform_scene::{assert_near, Gravity, Ride};
use super::wide_floor_tests::shapes;

const SPEED: f32 = 3.0;
const JUMP: f32 = 6.0;

#[test]
fn a_platform_that_ends_gives_no_velocity() {
    type End = fn(&mut Ride);
    let ends: [(&str, End); 5] = [
        ("destroyed", |ride| {
            let platform = ride.platform;
            ride.world.despawn(platform);
        }),
        ("a sensor", |ride| {
            let platform = ride.platform;
            ride.world
                .get_component_mut::<Collider>(platform)
                .unwrap()
                .sensor = true;
        }),
        ("static", |ride| {
            let platform = ride.platform;
            let body = ride.world.get_component_mut::<Body>(platform).unwrap();
            body.kind = BodyKind::Static;
        }),
        ("dynamic", |ride| {
            let platform = ride.platform;
            let body = ride.world.get_component_mut::<Body>(platform).unwrap();
            body.kind = BodyKind::Dynamic;
        }),
        ("teleported", |ride| {
            let platform = ride.platform;
            ride.transform(platform).position.y -= 5.0;
            ride.world.insert_component(platform, PhysicsTeleport);
        }),
    ];
    for shape in shapes() {
        for (name, end) in &ends {
            for jump in [0.0, JUMP] {
                let mut ride = Ride::new();
                let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
                ride.steps(&mut rider, 30, Vect::X * SPEED);
                ride.move_rider(&mut rider);
                let platform = ride.platform;
                ride.transform(platform).position += Vect::X * SPEED * FIXED_DT;
                end(&mut ride);
                ride.end_step();
                let start = ride.transform(rider.entity).position;
                rider.velocity = Vect::Y * jump;
                ride.move_rider(&mut rider);
                let case = format!("{shape:?} on a platform that is {name}");
                assert_near(rider.velocity, Vect::Y * jump, &case);
                let moved = rider.movement.position - start;
                assert_near(moved, Vect::Y * jump * FIXED_DT, &case);
            }
        }
    }
}

/// An `onUpdate` hook, a tool or the editor can change the platform between two fixed steps.
#[test]
fn a_platform_that_an_edit_puts_at_another_place_gives_no_velocity() {
    for shape in shapes() {
        for jump in [0.0, JUMP] {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
            ride.steps(&mut rider, 30, Vect::X * SPEED);
            let platform = ride.platform;
            ride.transform(platform).position.y -= 5.0;
            ride.physics.prepare_queries(&ride.world);
            let start = ride.transform(rider.entity).position;
            rider.velocity = Vect::Y * jump;
            ride.move_rider(&mut rider);
            let case = format!("{shape:?} on a platform that an edit moved");
            assert_near(rider.velocity, Vect::Y * jump, &case);
            let moved = rider.movement.position - start;
            assert_near(moved, Vect::Y * jump * FIXED_DT, &case);
        }
    }
}

#[test]
fn a_character_that_the_script_puts_at_another_place_leaves_its_platform() {
    for shape in shapes() {
        for before_the_step in [false, true] {
            let mut ride = Ride::new();
            let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
            ride.steps(&mut rider, 30, Vect::X * SPEED + Vect::Y * SPEED);
            if before_the_step {
                ride.move_rider(&mut rider);
            }
            let place = Vect::X * -20.0 + Vect::Y * 9.0;
            ride.transform(rider.entity).position = place;
            if before_the_step {
                ride.end_step();
            } else {
                ride.physics.prepare_queries(&ride.world);
            }
            ride.move_rider(&mut rider);
            let case = format!("{shape:?} at a new place");
            assert_near(rider.velocity, Vect::ZERO, &case);
            assert_near(rider.movement.position, place, &case);
        }
    }
}

#[test]
fn a_floating_character_has_no_platform() {
    for shape in shapes() {
        let mut ride = Ride::new();
        let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
        let speed = Vect::X * SPEED;
        ride.steps(&mut rider, 30, speed);
        let start = ride.transform(rider.entity).position;
        rider.settings.motion_mode = MotionMode::Floating;
        ride.steps(&mut rider, 10, speed);
        let case = format!("{shape:?} in floating mode");
        assert_near(rider.velocity, Vect::ZERO, &case);
        assert_near(ride.transform(rider.entity).position, start, &case);
        // The first grounded move after it has no platform of the time before.
        rider.settings.motion_mode = MotionMode::Grounded;
        rider.velocity = Vect::Y * JUMP;
        ride.step(&mut rider, speed);
        assert_near(rider.velocity, Vect::Y * JUMP, &case);
    }
}
