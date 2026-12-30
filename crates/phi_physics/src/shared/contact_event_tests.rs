//! Which touches give an event, and to which entities.

use phi_scene::{
    set_parent, Body, BodyKind, CharacterBody, CollisionExceptions, Joint, JointKind,
    KeepTransform, PhysicsEventKind,
};

use super::contact_scene::{enter, exit, ContactScene};
use super::dim::{rapier_math, Vect};
use crate::PhysicsSettings;

#[test]
fn a_touch_gives_one_enter_and_one_exit_if_one_collider_asks_for_them() {
    for asks in [[true, false], [false, true], [true, true], [false, false]] {
        let mut scene = ContactScene::new();
        let wall = scene.body(Vect::ZERO, BodyKind::Static);
        let body = scene.body(Vect::X * 3.0, BodyKind::Dynamic);
        for (entity, asks) in [wall, body].into_iter().zip(asks) {
            scene.collider(entity).contact_events = asks;
        }
        let expected = |event| {
            if asks == [false; 2] {
                vec![]
            } else {
                vec![event]
            }
        };
        assert_eq!(scene.steps(3), []);

        scene.ride.transform(body).position = Vect::X;
        assert_eq!(scene.steps(5), expected(enter(wall, body)), "{asks:?}");
        scene.ride.transform(body).position = Vect::X * 3.0;
        assert_eq!(scene.steps(5), expected(exit(wall, body)), "{asks:?}");
    }
}

#[test]
fn a_body_that_rests_and_sleeps_keeps_its_touch() {
    let mut scene = ContactScene::new();
    scene.ride.world.insert_resource(PhysicsSettings::default());
    let floor = scene.body(Vect::ZERO, BodyKind::Static);
    let body = scene.body(Vect::Y * 1.5, BodyKind::Dynamic);
    assert_eq!(scene.steps(400), [enter(floor, body)]);
    assert!(scene.ride.physics.body(body).unwrap().is_sleeping());

    scene.ride.transform(body).position = Vect::Y * 9.0;
    assert_eq!(scene.steps(5), [exit(floor, body)]);
}

/// Rapier starts a contact a little before the shapes meet, and keeps it for a little longer.
#[test]
fn a_small_gap_is_a_touch() {
    let mut scene = ContactScene::new();
    let wall = scene.body(Vect::ZERO, BodyKind::Static);
    let body = scene.body(Vect::X * 1.04, BodyKind::Dynamic);
    for (gap, expected) in [
        (0.04, vec![]),
        (0.01, vec![enter(wall, body)]),
        (0.04, vec![]),
        (0.1, vec![exit(wall, body)]),
    ] {
        scene.ride.transform(body).position = Vect::X * (1.0 + gap);
        assert_eq!(scene.steps(3), expected, "{gap}");
    }
}

/// The body moves 5 units in one step, so it goes past the wall if nothing sweeps it.
#[test]
fn a_fast_body_gives_its_enter() {
    for (kind, ccd) in [
        (BodyKind::Static, false),
        (BodyKind::Static, true),
        (BodyKind::Kinematic, true),
        (BodyKind::Dynamic, true),
    ] {
        let mut scene = ContactScene::new();
        let wall = scene.body(Vect::X * 2.5, kind);
        scene.resize(wall, 0.01, 2.0);
        let bullet = scene.part(Vect::ZERO);
        scene.resize(bullet, 0.05, 0.05);
        scene.ride.world.insert_component(
            bullet,
            Body {
                kind: BodyKind::Dynamic,
                ccd,
                ..Default::default()
            },
        );
        scene.step();
        let handle = scene.ride.physics.bodies[&bullet.index].handle;
        let speed = rapier_math::vector(Vect::X * 300.0);
        scene.ride.physics.rapier.bodies[handle].set_linvel(speed, true);
        let events = scene.steps(10);
        assert_eq!(events.first(), Some(&enter(wall, bullet)), "{kind:?}");
    }
}

/// Rapier makes no contacts for them. A script of a character reads its slide collisions.
#[test]
fn two_bodies_that_are_not_dynamic_give_no_event() {
    let kinds = [BodyKind::Static, BodyKind::Kinematic];
    for first in kinds {
        for second in kinds {
            let mut scene = ContactScene::new();
            scene.body(Vect::ZERO, first);
            scene.body(Vect::X * 0.9, second);
            assert_eq!(scene.steps(3), [], "{first:?} and {second:?}");
        }
    }
}

#[test]
fn a_character_gives_events_only_with_a_dynamic_body() {
    let mut scene = ContactScene::new();
    let character = scene.part(Vect::ZERO);
    scene
        .ride
        .world
        .insert_component(character, CharacterBody::default());
    scene.body(Vect::X * -0.5 - Vect::Y, BodyKind::Static);
    let barrel = scene.body(Vect::X, BodyKind::Dynamic);
    assert_eq!(scene.steps(3), [enter(character, barrel)]);
}

/// The rule of the sensors: each event names the entities of the two colliders.
#[test]
fn a_body_with_child_colliders_gives_one_event_for_each_child() {
    let mut scene = ContactScene::new();
    let floor = scene.body(Vect::ZERO, BodyKind::Static);
    scene.resize(floor, 5.0, 0.5);
    let body = scene.body(Vect::Y * 1.0, BodyKind::Dynamic);
    let children = [-2.0, 2.0].map(|x| {
        let child = scene.part(Vect::X * x);
        set_parent(
            &mut scene.ride.world,
            child,
            Some(body),
            KeepTransform::Local,
        )
        .unwrap();
        child
    });
    let pairs = [body, children[0], children[1]].map(|entity| (floor, entity));
    let entered = pairs.map(|(floor, entity)| enter(floor, entity));
    assert_eq!(scene.steps(3), entered);
    scene.ride.transform(body).position = Vect::Y * 5.0;
    let exited = pairs.map(|(floor, entity)| exit(floor, entity));
    assert_eq!(scene.steps(3), exited);
}

#[test]
fn a_sensor_with_contact_events_gives_only_trigger_events() {
    let mut scene = ContactScene::new();
    let [wall, body] = scene.touching_pair();
    scene.collider(wall).sensor = true;
    scene.ride.transform(body).position = Vect::X * 0.5;
    let entered = [(PhysicsEventKind::TriggerEnter, wall, body)];
    assert_eq!(scene.steps(3), entered);
}

#[test]
fn a_joint_or_an_exception_ends_a_touch() {
    for by_joint in [false, true] {
        let mut scene = ContactScene::new();
        let first = scene.body(Vect::ZERO, BodyKind::Dynamic);
        let second = scene.body(Vect::X, BodyKind::Dynamic);
        let world = &mut scene.ride.world;
        set_parent(world, second, Some(first), KeepTransform::Local).unwrap();
        assert_eq!(scene.steps(3), [enter(first, second)], "{by_joint}");
        let world = &mut scene.ride.world;
        if by_joint {
            let joint = Joint {
                enabled: true,
                anchor: Default::default(),
                kind: JointKind::Fixed,
            };
            world.insert_component(second, joint);
        } else {
            world.insert_component(second, CollisionExceptions(vec![first]));
        }
        assert_eq!(scene.steps(3), [exit(first, second)], "{by_joint}");
        let world = &mut scene.ride.world;
        world.remove_component::<Joint>(second);
        world.remove_component::<CollisionExceptions>(second);
        assert_eq!(scene.steps(3), [enter(first, second)], "{by_joint}");
    }
}
