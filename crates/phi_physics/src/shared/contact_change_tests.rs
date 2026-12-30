//! What an edit of a body or of a collider does to a touch. The sensors have the same rules.

use phi_core::Entity;
use phi_scene::{set_parent, BodyKind, KeepTransform, PhysicsEventKind};

use super::contact_scene::{enter, exit, ContactScene, Event};
use super::dim::{Collider, PhysicsTeleport, Vect};
use crate::PhysicsSettings;

/// The events of the steps after `edit` changed two boxes that touch.
fn events_after(edit: impl Fn(&mut ContactScene, [Entity; 2])) -> (Vec<Event>, [Entity; 2]) {
    let mut scene = ContactScene::new();
    let pair = scene.touching_pair();
    assert_eq!(scene.steps(3), [enter(pair[0], pair[1])]);
    edit(&mut scene, pair);
    (scene.steps(3), pair)
}

/// Each edit makes a new Rapier collider.
#[test]
fn an_edit_of_a_collider_that_still_touches_gives_no_event() {
    let (events, _) = events_after(|scene, [wall, body]| {
        scene.collider(wall).friction = 0.9;
        scene.resize(body, 0.5, 0.7);
    });
    assert_eq!(events, []);
    let (events, _) = events_after(|scene, [_, body]| {
        scene.collider(body).contact_events = true;
    });
    assert_eq!(events, []);
}

#[test]
fn an_edit_that_ends_the_touch_gives_an_exit() {
    let (events, [wall, body]) = events_after(|scene, [_, body]| scene.resize(body, 0.3, 0.5));
    assert_eq!(events, [exit(wall, body)]);
    let (events, [wall, body]) = events_after(|scene, [_, body]| {
        scene.collider(body).mask = Some(vec![]);
    });
    assert_eq!(events, [exit(wall, body)]);
}

#[test]
fn contact_events_can_go_off_and_on_during_a_touch() {
    let mut scene = ContactScene::new();
    let [wall, body] = scene.touching_pair();
    scene.step();
    scene.collider(wall).contact_events = false;
    assert_eq!(scene.steps(3), [exit(wall, body)]);
    scene.collider(wall).contact_events = true;
    assert_eq!(scene.steps(3), [enter(wall, body)]);
}

#[test]
fn a_new_kind_of_body_ends_and_starts_a_touch() {
    for kind in [BodyKind::Static, BodyKind::Kinematic] {
        for edits_the_wall in [false, true] {
            let case = format!("{kind:?}, {edits_the_wall}");
            let mut scene = ContactScene::new();
            let [wall, body] = scene.touching_pair();
            scene.step();
            scene.set_body(body, kind);
            assert_eq!(scene.steps(3), [exit(wall, body)], "{case}");
            scene.set_body(body, BodyKind::Dynamic);
            if edits_the_wall {
                scene.collider(wall).friction = 0.9;
            }
            assert_eq!(scene.steps(3), [enter(wall, body)], "{case}");
        }
    }
}

/// The pair had no contact before the release, and nothing moved for a long time.
#[test]
fn a_body_that_a_script_releases_beside_a_wall_gives_an_enter() {
    for kind in [BodyKind::Static, BodyKind::Kinematic] {
        let mut scene = ContactScene::new();
        let [wall, body] = scene.touching_pair();
        scene.set_body(body, kind);
        assert_eq!(scene.steps(200), [], "{kind:?}");
        scene.set_body(body, BodyKind::Dynamic);
        assert_eq!(scene.steps(3), [enter(wall, body)], "{kind:?}");
    }
}

#[test]
fn an_edit_of_the_floor_below_a_body_that_sleeps_gives_no_event() {
    let mut scene = ContactScene::new();
    scene.ride.world.insert_resource(PhysicsSettings::default());
    let floor = scene.body(Vect::ZERO, BodyKind::Static);
    let body = scene.body(Vect::Y, BodyKind::Dynamic);
    assert_eq!(scene.steps(300), [enter(floor, body)]);
    assert!(scene.ride.physics.body(body).unwrap().is_sleeping());
    scene.collider(floor).friction = 0.9;
    assert_eq!(scene.steps(5), []);
}

/// In one step, the pair leaves the sensor and touches.
#[test]
fn a_sensor_that_becomes_solid_gives_an_exit_and_an_enter() {
    let mut scene = ContactScene::new();
    let [wall, body] = scene.touching_pair();
    scene.collider(wall).sensor = true;
    let trigger = |kind| (kind, wall, body);
    scene.ride.transform(body).position = Vect::X * 0.99;
    assert_eq!(scene.steps(3), [trigger(PhysicsEventKind::TriggerEnter)]);
    scene.collider(wall).sensor = false;
    let changed = [trigger(PhysicsEventKind::TriggerExit), enter(wall, body)];
    assert_eq!(scene.steps(3), changed);
    scene.collider(wall).sensor = true;
    let changed = [trigger(PhysicsEventKind::TriggerEnter), exit(wall, body)];
    assert_eq!(scene.steps(1), changed);
}

#[test]
fn a_teleport_gives_an_exit_only_if_the_touch_ends() {
    for (place, touches) in [(-Vect::X, true), (Vect::X * 4.0, false)] {
        let (events, [wall, body]) = events_after(|scene, [_, body]| {
            scene.ride.transform(body).position = place;
            scene.ride.world.insert_component(body, PhysicsTeleport);
        });
        let expected = if touches {
            vec![]
        } else {
            vec![exit(wall, body)]
        };
        assert_eq!(events, expected, "{place}");
    }
}

#[test]
fn a_new_parent_that_keeps_the_place_gives_no_event() {
    let (events, _) = events_after(|scene, [_, body]| {
        let parent = scene.body(Vect::X * 9.0, BodyKind::Static);
        let world = &mut scene.ride.world;
        set_parent(world, body, Some(parent), KeepTransform::World).unwrap();
    });
    assert_eq!(events, []);
}

/// A collider with no body of its own goes to the body above it. Two colliders of one body never
/// touch.
#[test]
fn a_collider_that_goes_to_the_other_body_gives_an_exit() {
    let mut scene = ContactScene::new();
    let body = scene.body(Vect::ZERO, BodyKind::Dynamic);
    let part = scene.part(Vect::X);
    assert_eq!(scene.steps(3), [enter(body, part)]);
    let world = &mut scene.ride.world;
    set_parent(world, part, Some(body), KeepTransform::World).unwrap();
    assert_eq!(scene.steps(3), [exit(body, part)]);
}

#[test]
fn a_removed_collider_gives_an_exit_and_a_removed_entity_gives_none() {
    let (events, [wall, body]) = events_after(|scene, [_, body]| {
        scene.ride.world.remove_component::<Collider>(body);
    });
    assert_eq!(events, [exit(wall, body)]);
    let (events, _) = events_after(|scene, [_, body]| {
        scene.ride.world.despawn(body);
    });
    assert_eq!(events, []);
}

/// The new entity gets the index of the old one.
#[test]
fn a_new_entity_in_the_place_of_a_removed_one_gives_its_own_enter() {
    let mut scene = ContactScene::new();
    let [wall, old] = scene.touching_pair();
    scene.step();
    scene.ride.world.despawn(old);
    let new = scene.body(Vect::X, BodyKind::Dynamic);
    assert_eq!(new.index, old.index);
    assert_eq!(scene.steps(3), [enter(wall, new)]);
}
