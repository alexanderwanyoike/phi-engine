//! `moveAndSlide` does not see a body that is joined to the character, and not a body with a
//! collision exception.

use phi_core::Entity;
use phi_scene::{
    set_parent, Body, BodyKind, CharacterBody, CollisionExceptions, Joint, JointKind,
    KeepTransform, MotionMode,
};

use super::character_scene::{box_shape, FIXED_DT};
use super::dim::Vect;
use super::platform_scene::{assert_near, Gravity, Ride, Rider, HALF_HEIGHT, MARGIN};

const SPEED: f32 = 3.0;
const MODES: [MotionMode; 2] = [MotionMode::Grounded, MotionMode::Floating];

/// A character of 0.5 by 1 unit with its center at the origin.
fn character(mode: MotionMode) -> (Ride, Rider) {
    let mut ride = Ride::with_no_platform();
    let mut rider = ride.rider(&box_shape(0.25, 0.5), Gravity::Never, 0.0);
    ride.transform(rider.entity).position = Vect::ZERO;
    rider.settings = CharacterBody {
        motion_mode: mode,
        ..Default::default()
    };
    (ride, rider)
}

/// A kinematic panel of 0.5 by 2 units on a joint of the character.
fn join_panel(ride: &mut Ride, rider: &Rider, position: Vect) -> Entity {
    let panel = ride.wall(position, 0.25, 1.0);
    let kinematic = Body {
        kind: BodyKind::Kinematic,
        ..Default::default()
    };
    ride.world.insert_component(panel, kinematic);
    let joint = Joint {
        enabled: true,
        anchor: Default::default(),
        kind: JointKind::Fixed,
    };
    ride.world.insert_component(panel, joint);
    set_parent(
        &mut ride.world,
        panel,
        Some(rider.entity),
        KeepTransform::World,
    )
    .unwrap();
    ride.physics.prepare_queries(&ride.world);
    panel
}

fn walk(ride: &mut Ride, rider: &mut Rider, count: usize) {
    for _ in 0..count {
        rider.velocity = Vect::X * SPEED;
        ride.move_rider(rider);
        ride.end_step();
    }
}

#[test]
fn a_character_walks_with_a_joined_panel_in_front_of_it() {
    for mode in MODES {
        let (mut ride, mut rider) = character(mode);
        let panel = join_panel(&mut ride, &rider, Vect::X * 0.505);
        walk(&mut ride, &mut rider, 30);
        let full_way = SPEED * 30.0 * FIXED_DT;
        let place = ride.transform(rider.entity).position;
        assert_near(place, Vect::X * full_way, "the walk");

        // A broken joint gives no exception. The panel is still a child, so it moves on in front.
        let joint = ride.world.get_component_mut::<Joint>(panel);
        joint.unwrap().enabled = false;
        ride.physics.prepare_queries(&ride.world);
        walk(&mut ride, &mut rider, 30);
        let way = ride.transform(rider.entity).position.x - place.x;
        assert!(way < 0.5 * full_way, "{way}");
    }
}

/// One of the two bodies has the other in its list.
#[test]
fn a_character_walks_through_a_wall_with_an_exception() {
    for from_wall in [false, true] {
        for mode in MODES {
            let (mut ride, mut rider) = character(mode);
            let wall = ride.platform_at(Vect::X * 4.6);
            let (own, other) = if from_wall {
                (wall, rider.entity)
            } else {
                (rider.entity, wall)
            };
            let exceptions = CollisionExceptions(vec![other]);
            ride.world.insert_component(own, exceptions);
            ride.physics.prepare_queries(&ride.world);
            walk(&mut ride, &mut rider, 30);
            let place = ride.transform(rider.entity).position;
            assert_near(place, Vect::X * SPEED * 30.0 * FIXED_DT, "the walk");
        }
    }
}

/// The wall on the left pushes the character out. The panel does not stop this push.
#[test]
fn a_joined_panel_does_not_stop_the_push_out_of_a_wall() {
    let (mut ride, mut rider) = character(MotionMode::Floating);
    ride.wall(Vect::X * -0.65, 0.5, 2.0);
    join_panel(&mut ride, &rider, Vect::X * 0.505);
    rider.velocity = Vect::ZERO;
    ride.move_rider(&mut rider);
    let place = ride.transform(rider.entity).position;
    assert_near(place, Vect::X * (0.1 + MARGIN), "the push");
}

#[test]
fn a_joined_panel_gives_no_push_and_no_floor() {
    for mode in MODES {
        for panel in [Vect::X * 0.3, Vect::Y * -1.6] {
            let (mut ride, mut rider) = character(mode);
            join_panel(&mut ride, &rider, panel);
            rider.velocity = Vect::Y * -1.0;
            ride.move_rider(&mut rider);
            let place = ride.transform(rider.entity).position;
            assert_near(place, Vect::Y * -FIXED_DT, "the fall");
            assert!(!rider.is_on_floor());
            assert!(rider.movement.collisions.is_empty());
        }
    }
}

/// The platform moves the character, and the panel is in front of it.
#[test]
fn a_joined_panel_does_not_stop_the_ride_on_a_platform() {
    let mut ride = Ride::new();
    let mut rider = ride.rider(&box_shape(0.25, HALF_HEIGHT), Gravity::Always, 0.0);
    join_panel(&mut ride, &rider, Vect::X * 0.505 + Vect::Y * 2.0);
    ride.steps(&mut rider, 30, Vect::X * SPEED);
    let place = ride.place(&rider);
    // The character follows one step after the platform starts.
    let expected = Vect::X * -SPEED * FIXED_DT + Vect::Y * MARGIN;
    assert_near(place, expected, "the ride");
}

#[test]
fn a_platform_with_an_exception_leaves_the_character() {
    let mut ride = Ride::new();
    let mut rider = ride.rider(&box_shape(0.25, HALF_HEIGHT), Gravity::Always, 0.0);
    ride.steps(&mut rider, 5, Vect::X * SPEED);
    rider.gravity = Gravity::Never;
    rider.velocity = Vect::ZERO;
    let place = ride.transform(rider.entity).position;
    let exceptions = CollisionExceptions(vec![ride.platform]);
    ride.world.insert_component(rider.entity, exceptions);
    ride.physics.prepare_queries(&ride.world);
    ride.steps(&mut rider, 5, Vect::X * SPEED);
    assert_near(ride.transform(rider.entity).position, place, "the leave");
}

/// The new wall gets the index of the old one.
#[test]
fn an_exception_to_an_old_entity_does_not_open_a_new_wall() {
    let (mut ride, mut rider) = character(MotionMode::Grounded);
    let old = ride.platform_at(Vect::X * 4.6);
    let exceptions = CollisionExceptions(vec![old]);
    ride.world.insert_component(rider.entity, exceptions);
    ride.physics.prepare_queries(&ride.world);
    ride.world.despawn(old);
    let new = ride.platform_at(Vect::X * 4.6);
    assert_eq!(new.index, old.index);
    ride.physics.prepare_queries(&ride.world);
    walk(&mut ride, &mut rider, 30);
    assert!(ride.transform(rider.entity).position.x < 0.35);
}
