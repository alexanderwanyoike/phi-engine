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

#[test]
fn a_reset_of_the_released_body_itself_removes_its_velocity() {
    let mut throw = Throw::in_motion();
    throw.step(
        |_| (),
        |throw| {
            throw.release();
            throw.reset(throw.object);
        },
    );
    assert_motion(&throw, new_place() - Vect::Y * FAR, Vect::ZERO);
}

#[test]
fn a_dynamic_body_that_had_a_step_stays_when_its_parent_teleports() {
    let mut throw = Throw::in_motion();
    throw.step(|_| (), Throw::release);
    throw.step(|_| (), teleport);
    let place = new_place() - Vect::Y * FAR + Vect::X * 2.0 * ONE_STEP;
    assert_motion(&throw, place, Vect::X * SPEED);
}
