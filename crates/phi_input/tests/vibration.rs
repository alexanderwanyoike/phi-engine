//! The rules of the vibration, with no gamepad. See the Controller vibration HLDD.

use std::time::Duration;

use phi_core::{Time, World};
use phi_input::{
    vibrate, InputState, MotorCommand, MotorLevels, Pulse, PulseGate, Vibration, VibrationStatus,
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
