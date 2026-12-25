//! A teleport of an entity takes the bodies below it to the new place, with no velocity.

use super::dim::Vect;
use super::release_scene::{assert_motion, Throw, ONE_STEP, SPEED};

const FAR: f32 = 40.0;

/// The place of the object after the 3 steps of `Throw::in_motion` and the teleport.
fn new_place() -> Vect {
    Vect::X * (1.0 + 3.0 * ONE_STEP) + Vect::Y * FAR
}

fn teleport(throw: &mut Throw) {
    throw.move_hand(Vect::Y * FAR);
    throw.reset(throw.hand);
}

fn teleport_and_release(throw: &mut Throw) {
    teleport(throw);
    throw.release();
}

#[test]
fn a_kinematic_body_below_a_teleported_entity_gets_no_velocity() {
    let mut throw = Throw::in_motion();
    throw.step(|_| (), teleport);
    assert_motion(&throw, new_place(), Vect::ZERO);
}

#[test]
fn a_teleport_in_the_phase_of_the_release_gives_the_new_place_and_no_velocity() {
    let mut throw = Throw::in_motion();
    throw.step(teleport_and_release, |_| ());
    assert_motion(&throw, new_place(), Vect::ZERO);

    let mut throw = Throw::in_motion();
    throw.step(|_| (), teleport_and_release);
    assert_motion(&throw, new_place(), Vect::ZERO);
}

/// `onUpdate` and `onFixedUpdate` of one frame are before the same physics step.
#[test]
fn a_teleport_and_a_release_in_two_phases_before_one_step_give_the_same() {
    let mut throw = Throw::in_motion();
    throw.step(Throw::release, teleport);
    assert_motion(&throw, new_place(), Vect::ZERO);

    let mut throw = Throw::in_motion();
    throw.step(teleport, Throw::release);
    assert_motion(&throw, new_place(), Vect::ZERO);
}

/// The usual throw also takes the object from the hand. It was below the character at the teleport.
#[test]
fn a_teleport_and_a_throw_with_no_parent_give_the_new_place_and_no_velocity() {
    fn throw_away(throw: &mut Throw) {
        throw.set_parent(None);
        throw.release();
    }
    type Edit = fn(&mut Throw);
    let nothing: Edit = |_| ();
    let teleport_and_throw: Edit = |throw| {
        teleport(throw);
        throw_away(throw);
    };
    let teleport_and_leave: Edit = |throw| {
        teleport(throw);
        throw.set_parent(None);
    };
    for (update, fixed) in [
        (teleport_and_throw, nothing),
        (nothing, teleport_and_throw),
        (teleport as Edit, throw_away as Edit),
        (teleport_and_leave, Throw::release as Edit),
    ] {
        let mut throw = Throw::in_motion();
        throw.step(update, fixed);
        assert_motion(&throw, new_place(), Vect::ZERO);
    }
}

#[test]
fn a_reset_of_a_root_body_that_is_released_removes_its_velocity() {
    let mut throw = Throw::in_motion();
    throw.set_parent(None);
    throw.step(
        |throw| {
            throw.release();
            throw.reset(throw.object);
        },
        |_| (),
    );
    assert_motion(&throw, new_place() - Vect::Y * FAR, Vect::ZERO);
}

/// A character does not go with its parent, so its own step stays a motion.
#[test]
fn a_teleport_is_no_teleport_of_a_character_below_the_entity() {
    let mut throw = Throw::new();
    throw.make_character();
    throw.step(|_| (), |_| ());
    throw.step(
        |_| (),
        |throw| {
            throw.walk(Vect::X * SPEED);
            teleport(throw);
        },
    );
    assert_motion(&throw, Vect::X * (1.0 + ONE_STEP), Vect::X * SPEED);
}

#[test]
fn a_dynamic_body_that_had_a_step_stays_when_its_parent_teleports() {
    let mut throw = Throw::in_motion();
    throw.step(|_| (), Throw::release);
    throw.step(|_| (), teleport);
    let place = new_place() - Vect::Y * FAR + Vect::X * 2.0 * ONE_STEP;
    assert_motion(&throw, place, Vect::X * SPEED);
}
