//! A kinematic body that becomes dynamic keeps the velocity of its last step.

use std::f32::consts::FRAC_PI_2;

use phi_scene::{Body, BodyKind};

use super::character_scene::tilt;
use super::dim::{rotate, Vect};
use super::release_scene::{assert_motion, Throw, ONE_STEP, SPEED};

/// The place of the object after the 3 steps of `Throw::in_motion`.
fn start() -> Vect {
    Vect::X * (1.0 + 3.0 * ONE_STEP)
}

/// One step in which the object becomes dynamic in `onUpdate` or in `onFixedUpdate`.
fn release(throw: &mut Throw, in_update: bool) {
    if in_update {
        throw.step(Throw::release, |_| ());
    } else {
        throw.step(|_| (), Throw::release);
    }
}

#[test]
fn a_body_that_moves_alone_keeps_its_velocity() {
    for in_update in [true, false] {
        let mut throw = Throw::new();
        throw.set_parent(None);
        for step in 1..=3 {
            throw.step(
                |_| (),
                |throw| {
                    let transform = throw.transform(throw.object);
                    transform.position += Vect::X * ONE_STEP;
                    transform.rotation = tilt(0.05 * step as f32);
                },
            );
        }
        release(&mut throw, in_update);
        assert_motion(&throw, start() + Vect::X * ONE_STEP, Vect::X * SPEED);
        let direction = rotate(throw.transform(throw.object).rotation, Vect::X);
        let expected = rotate(tilt(0.2), Vect::X);
        assert!(direction.abs_diff_eq(expected, 1e-4), "{direction}");
    }
}

/// Rapier turns a body on with the spin that it has, also when its rotation is locked.
#[test]
fn a_released_body_with_a_locked_rotation_does_not_turn() {
    let mut throw = Throw::new();
    throw.set_parent(None);
    let body = throw.world.get_component_mut::<Body>(throw.object);
    body.unwrap().lock_rotation = true;
    let turn = |throw: &mut Throw| throw.transform(throw.object).rotation = tilt(0.05);
    throw.step(|_| (), turn);
    for _ in 0..10 {
        throw.step(|_| (), Throw::release);
    }
    let direction = rotate(throw.transform(throw.object).rotation, Vect::X);
    let expected = rotate(tilt(0.05), Vect::X);
    assert!(direction.abs_diff_eq(expected, 1e-4), "{direction}");
}

#[test]
fn a_released_body_flies_on_with_no_force() {
    let mut throw = Throw::in_motion();
    throw.step(|_| (), Throw::release);
    for _ in 0..30 {
        throw.step(|_| (), |_| ());
    }
    assert_motion(&throw, start() + Vect::X * 31.0 * ONE_STEP, Vect::X * SPEED);
}

/// The velocity of the body moves it in this step. The motion of the parent must not add to it.
#[test]
fn a_parent_that_moves_in_the_same_fixed_update_moves_the_body_one_time() {
    let mut throw = Throw::in_motion();
    throw.step(
        |_| (),
        |throw| {
            throw.move_hand(Vect::X * ONE_STEP);
            throw.release();
        },
    );
    assert_motion(&throw, start() + Vect::X * ONE_STEP, Vect::X * SPEED);
}

#[test]
fn a_parent_that_update_moved_or_turned_takes_the_body_with_it() {
    type Edit = fn(&mut Throw);
    let edits: [(Edit, Vect); 2] = [
        (
            |throw| throw.move_hand(Vect::Y * 0.5),
            start() + Vect::Y * 0.5,
        ),
        // The object is 1 unit from the hand.
        (
            |throw| throw.turn_hand(FRAC_PI_2),
            start() - Vect::X + Vect::Y,
        ),
    ];
    for (edit, place) in edits {
        let mut throw = Throw::in_motion();
        throw.step(
            |throw| {
                edit(throw);
                throw.release();
            },
            |_| (),
        );
        assert_motion(&throw, place + Vect::X * ONE_STEP, Vect::X * SPEED);

        let mut throw = Throw::in_motion();
        throw.step(edit, Throw::release);
        assert_motion(&throw, place + Vect::X * ONE_STEP, Vect::X * SPEED);
    }
}

/// The object starts at the place of the hand after its move, so it is one step in front of it.
#[test]
fn a_thrown_body_that_leaves_its_parent_in_the_same_step_does_not_jump_back() {
    let mut throw = Throw::in_motion();
    throw.step(
        |_| (),
        |throw| {
            throw.move_hand(Vect::X * ONE_STEP);
            throw.set_parent(None);
            throw.release();
        },
    );
    assert_motion(&throw, start() + Vect::X * 2.0 * ONE_STEP, Vect::X * SPEED);
}

#[test]
fn a_static_body_that_becomes_dynamic_starts_with_no_velocity() {
    let mut throw = Throw::in_motion();
    throw.step(|_| (), |throw| throw.set_kind(BodyKind::Static));
    throw.step(|throw| throw.move_hand(Vect::X * ONE_STEP), Throw::release);
    assert_motion(&throw, start() + Vect::X * ONE_STEP, Vect::ZERO);
}

/// A hand that stands still gives no velocity.
#[test]
fn a_body_that_did_not_move_in_the_last_step_starts_with_no_velocity() {
    let mut throw = Throw::in_motion();
    throw.step(|_| (), |_| ());
    throw.step(|_| (), Throw::release);
    assert_motion(&throw, start(), Vect::ZERO);
}
