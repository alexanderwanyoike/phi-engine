//! The rules of the vibration, with no gamepad. See the Controller vibration HLDD.

use std::time::Duration;

use phi_core::{Time, World};
use phi_input::{
    stop_vibration, vibrate, InputState, MotorCommand, MotorLevels, Pulse, PulseGate, Vibration,
    VibrationStatus, VibrationStrength,
};

/// A world with the time, the input and a vibration with a ready gamepad.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Time::default());
    world.insert_resource(InputState::default());
    let mut vibration = Vibration::default();
    vibration.set_pad(VibrationStatus::Ready);
    world.insert_resource(vibration);
    world
}

fn pulse(low: f32, high: f32, seconds: f32) -> Pulse {
    Pulse::new(MotorLevels::new(low, high).unwrap(), seconds).unwrap()
}

fn strength(strength: f32, seconds: f32) -> Pulse {
    pulse(strength, strength, seconds)
}

fn start(low: f32, high: f32, seconds: f32) -> Option<MotorCommand> {
    let levels = MotorLevels::new(low, high).unwrap();
    Some(MotorCommand::Start { levels, seconds })
}

fn change(low: f32, high: f32, seconds: f32) -> Option<MotorCommand> {
    let levels = MotorLevels::new(low, high).unwrap();
    Some(MotorCommand::Change { levels, seconds })
}

/// Checks a command with a small tolerance, because `Duration` keeps nanoseconds and `f32`
/// cannot show each of them.
#[track_caller]
fn assert_command(command: Option<MotorCommand>, expected: Option<MotorCommand>) {
    let parts = |command| match command {
        Some(MotorCommand::Start { levels, seconds }) => Some((0, levels, seconds)),
        Some(MotorCommand::Change { levels, seconds }) => Some((1, levels, seconds)),
        Some(MotorCommand::Stop) => Some((2, MotorLevels::ZERO, 0.0)),
        None => None,
    };
    let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
    let same = match (parts(command), parts(expected)) {
        (Some((kind, levels, seconds)), Some((want_kind, want_levels, want_seconds))) => {
            kind == want_kind
                && near(levels.low(), want_levels.low())
                && near(levels.high(), want_levels.high())
                && near(seconds, want_seconds)
        }
        (None, None) => true,
        _ => false,
    };
    assert!(same, "got {command:?}, expected {expected:?}");
}

fn advance(world: &mut World, seconds: f32) -> Option<MotorCommand> {
    let vibration = world.get_resource_mut::<Vibration>().unwrap();
    vibration.advance(Duration::from_secs_f32(seconds), PulseGate::Open)
}

#[test]
fn a_new_pulse_loses_no_time_in_its_first_update() {
    let mut world = world();
    vibrate(&mut world, pulse(0.5, 0.5, 0.1));

    let command = advance(&mut world, 0.5);

    assert_eq!(
        command,
        Some(MotorCommand::Start {
            levels: MotorLevels::new(0.5, 0.5).unwrap(),
            seconds: 0.1,
        })
    );
}

#[test]
fn two_pulses_add_their_levels_up_to_1_and_the_end_of_the_shorter_one_changes_the_mix() {
    let mut world = world();
    vibrate(&mut world, pulse(0.8, 0.2, 0.5));
    vibrate(&mut world, strength(0.4, 0.1));

    assert_command(advance(&mut world, 0.1), start(1.0, 0.6, 0.5));
    assert_command(advance(&mut world, 0.05), None);
    assert_command(advance(&mut world, 0.05), change(0.8, 0.2, 0.4));
    assert_command(advance(&mut world, 0.2), None);
    assert_command(advance(&mut world, 0.2), None);
}

#[test]
fn a_pulse_in_a_mix_with_the_same_levels_and_a_longer_time_gives_a_change() {
    let mut world = world();
    vibrate(&mut world, strength(1.0, 0.2));
    assert_command(advance(&mut world, 0.1), start(1.0, 1.0, 0.2));

    vibrate(&mut world, strength(1.0, 1.0));

    assert_command(advance(&mut world, 0.1), change(1.0, 1.0, 1.0));
}

#[test]
fn a_stop_ends_all_pulses_with_one_stop_command() {
    let mut world = world();
    vibrate(&mut world, strength(0.5, 1.0));
    vibrate(&mut world, strength(0.2, 2.0));
    advance(&mut world, 0.1);

    stop_vibration(&mut world);

    assert_command(advance(&mut world, 0.1), Some(MotorCommand::Stop));
    assert_command(advance(&mut world, 0.1), None);
}

#[test]
fn a_stop_with_no_live_pulse_gives_no_command() {
    let mut world = world();
    vibrate(&mut world, strength(0.5, 0.1));
    advance(&mut world, 0.1);
    advance(&mut world, 0.1);

    stop_vibration(&mut world);

    assert_command(advance(&mut world, 0.1), None);
}

fn set_strength(world: &mut World, strength: f32) {
    let vibration = world.get_resource_mut::<Vibration>().unwrap();
    vibration.set_strength(VibrationStrength::new(strength).unwrap());
}

fn status(world: &World) -> VibrationStatus {
    world.get_resource::<Vibration>().unwrap().status()
}

#[test]
fn the_strength_of_the_player_multiplies_the_mix() {
    let mut world = world();
    set_strength(&mut world, 0.5);

    vibrate(&mut world, pulse(0.8, 0.4, 1.0));

    assert_command(advance(&mut world, 0.1), start(0.4, 0.2, 1.0));
}

#[test]
fn a_new_strength_changes_the_live_pulses_at_once() {
    let mut world = world();
    vibrate(&mut world, strength(1.0, 1.0));
    advance(&mut world, 0.1);

    set_strength(&mut world, 0.5);

    assert_command(advance(&mut world, 0.1), change(0.5, 0.5, 0.9));
}

#[test]
fn the_strength_0_ends_all_pulses_and_the_status_is_off() {
    let mut world = world();
    vibrate(&mut world, strength(1.0, 1.0));
    advance(&mut world, 0.1);

    set_strength(&mut world, 0.0);

    assert_command(advance(&mut world, 0.1), Some(MotorCommand::Stop));
    assert_eq!(status(&world), VibrationStatus::Off);
    vibrate(&mut world, strength(1.0, 1.0));
    assert_command(advance(&mut world, 0.1), None);
}

#[test]
fn a_strength_out_of_its_range_is_an_error() {
    for strength in [-0.1, 1.1, f32::NAN] {
        assert!(VibrationStrength::new(strength).is_err(), "{strength}");
    }
}

fn motors(world: &World) -> MotorLevels {
    world.get_resource::<Vibration>().unwrap().motors()
}

#[test]
fn a_gamepad_that_cannot_vibrate_plays_no_pulse_and_gives_its_status() {
    for pad in [
        VibrationStatus::Unsupported,
        VibrationStatus::NoGamepad,
        VibrationStatus::NoMotors,
    ] {
        let mut world = world();
        world.get_resource_mut::<Vibration>().unwrap().set_pad(pad);

        vibrate(&mut world, strength(1.0, 1.0));

        assert_command(advance(&mut world, 0.1), None);
        assert_eq!(status(&world), pad);
    }
}

#[test]
fn a_lost_gamepad_ends_all_pulses_with_no_command() {
    let mut world = world();
    vibrate(&mut world, strength(1.0, 1.0));
    advance(&mut world, 0.1);

    world.get_resource_mut::<Vibration>().unwrap().pad_lost();

    assert_command(advance(&mut world, 0.1), None);
    assert_eq!(motors(&world), MotorLevels::ZERO);
}

#[test]
fn the_motors_have_the_levels_of_the_mix_after_the_strength() {
    let mut world = world();
    set_strength(&mut world, 0.5);
    vibrate(&mut world, pulse(1.0, 0.4, 0.2));
    advance(&mut world, 0.1);

    assert_eq!(motors(&world), MotorLevels::new(0.5, 0.2).unwrap());
    advance(&mut world, 0.2);
    assert_eq!(motors(&world), MotorLevels::ZERO);
}
