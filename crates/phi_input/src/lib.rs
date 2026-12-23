//! Data-driven input plugin supporting raw keyboard/mouse/gamepad queries,
//! per-game `InputMap` action/axis bindings (Godot/Unity style), and synthetic playtest overrides.

mod action_map;
#[cfg(not(target_arch = "wasm32"))]
mod active_pad;
#[cfg(any(target_arch = "wasm32", test))]
mod browser_motors;
mod button_record;
mod button_states;
mod cursor;
mod cursor_mode;
mod cursor_state;
#[cfg(not(target_arch = "wasm32"))]
mod desktop_motors;
mod devices;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod fake_devices;
mod fixed_step_input;
mod gamepad;
mod gamepad_devices;
mod gilrs_devices;
mod input_device;
mod input_phase;
mod input_snapshot;
mod logged_pulse;
mod motor_command;
mod motor_levels;
mod pad_event;
mod pulse;
mod pulse_gate;
mod pulse_log;
#[cfg(not(target_arch = "wasm32"))]
mod rumble_effect;
mod state;
mod step_buttons;
mod stick_direction;
mod synthetic_actions;
mod vibration;
mod vibration_error;
mod vibration_status;
mod vibration_strength;
#[cfg(target_arch = "wasm32")]
mod web_pads;

pub use action_map::{AxisConfig, InputBinding, InputMap};
pub use button_record::ButtonRecord;
pub use cursor::Cursor;
pub use cursor_mode::CursorMode;
pub use cursor_state::CursorState;
pub use devices::{GamepadAxis, GamepadButton, KeyCode, MouseButton};
pub use gamepad::GamepadBackend;
pub use input_device::InputDevice;
pub use input_phase::InputPhase;
pub use input_snapshot::InputSnapshot;
pub use logged_pulse::LoggedPulse;
pub use motor_command::MotorCommand;
pub use motor_levels::MotorLevels;
pub use pulse::Pulse;
pub use pulse_gate::PulseGate;
pub use pulse_log::PulseLog;
pub use state::InputState;
pub use stick_direction::StickDirection;
pub use vibration::{stop_vibration, vibrate, Vibration};
pub use vibration_error::VibrationError;
pub use vibration_status::VibrationStatus;
pub use vibration_strength::VibrationStrength;

use std::time::Duration;

use phi_core::{App, Plugin, Stage, Time};

#[derive(Default)]
pub struct InputPlugin {
    pub map: InputMap,
}

impl InputPlugin {
    pub fn with_map(map: InputMap) -> Self {
        Self { map }
    }
}

impl Plugin for InputPlugin {
    fn name(&self) -> &'static str {
        "phi_input"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(InputState::with_map(self.map.clone()));
        app.insert_resource(Cursor::default());

        app.insert_resource(GamepadBackend::new());
        app.add_system(Stage::PreUpdate, |world| {
            // The asset plugin runs before input. For other pauses, `paused` is the pause at the start
            // of the frame.
            let paused = world
                .get_resource::<Time>()
                .is_some_and(|time| time.paused.is_some());
            let mut backend = world.remove_resource::<GamepadBackend>();
            if let Some(input) = world.get_resource_mut::<InputState>() {
                if let Some(b) = backend.as_mut() {
                    b.poll(input);
                }
                if paused {
                    input.evaluate_paused_frame();
                } else {
                    input.evaluate_frame();
                }
            }
            if let (Some(b), Some(vibration)) =
                (backend.as_mut(), world.get_resource_mut::<Vibration>())
            {
                b.sync_vibration(vibration);
            }
            if let Some(b) = backend {
                world.insert_resource(b);
            }
        });

        // The project loader adds this plugin first, so each fixed step starts before the
        // systems that read the input.
        app.add_system(Stage::FixedUpdate, |world| {
            if let Some(input) = world.get_resource_mut::<InputState>() {
                input.begin_fixed_step();
            }
        });

        app.add_system(Stage::PostUpdate, |world| {
            if let Some(input) = world.get_resource_mut::<InputState>() {
                input.end_frame();
            }
        });

        app.insert_resource(Vibration::default());
        // A headless app has no window host to measure the real time, so the frame time moves
        // the pulses on. A test with a fixed frame time then always gets the same result.
        app.add_system(Stage::PostUpdate, |world| {
            let gate = PulseGate::of(world);
            let delta = world.get_resource::<Time>().map_or(0.0, |time| time.delta);
            if let Some(vibration) = world.get_resource_mut::<Vibration>() {
                if !vibration.uses_window_host() {
                    vibration.advance(Duration::from_secs_f32(delta), gate);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;

    #[test]
    fn data_driven_input_map_tracks_pressed_and_just_pressed() {
        let mut map = InputMap::default();
        map.bind_action("jump", vec![InputBinding::Key(KeyCode::Space)]);
        map.bind_axis(
            "move_x",
            AxisConfig {
                positive: vec![InputBinding::Key(KeyCode::D)],
                negative: vec![InputBinding::Key(KeyCode::A)],
                gamepad_axis: None,
                invert_gamepad_axis: false,
                deadzone: 0.15,
            },
        );

        let mut input = InputState::with_map(map);
        input.set_key(KeyCode::Space, true);
        input.set_key(KeyCode::D, true);
        input.evaluate_frame();
        assert!(input.is_action_pressed("jump"));
        assert!(input.is_action_just_pressed("jump"));
        assert_eq!(input.axis("move_x"), 1.0);
        input.end_frame();

        // Still held on frame 2: pressed = true, just_pressed = false
        input.evaluate_frame();
        assert!(input.is_action_pressed("jump"));
        assert!(!input.is_action_just_pressed("jump"));
        input.end_frame();

        // Released on frame 3: just_released = true
        input.set_key(KeyCode::Space, false);
        input.evaluate_frame();
        assert!(!input.is_action_pressed("jump"));
        assert!(input.is_action_just_released("jump"));
    }

    #[test]
    fn an_input_without_the_focus_releases_all_and_ignores_the_gamepad() {
        let mut map = InputMap::default();
        map.bind_action("jump", vec![InputBinding::Key(KeyCode::Space)]);
        map.bind_action("light", vec![InputBinding::Gamepad(GamepadButton::South)]);
        let mut input = InputState::with_map(map);
        let south = || (HashSet::from([GamepadButton::South]), HashMap::new());
        input.set_key(KeyCode::Space, true);

        input.set_focused(false);
        let (buttons, axes) = south();
        input.set_gamepad_state(buttons, axes);
        input.evaluate_frame();
        assert!(!input.is_action_pressed("jump"));
        assert!(!input.is_action_pressed("light"));

        input.set_focused(true);
        let (buttons, axes) = south();
        input.set_gamepad_state(buttons, axes);
        input.evaluate_frame();
        assert!(!input.is_action_pressed("light"), "a held button");

        input.set_gamepad_state(HashSet::new(), HashMap::new());
        input.evaluate_frame();
        let (buttons, axes) = south();
        input.set_gamepad_state(buttons, axes);
        input.evaluate_frame();
        assert!(input.is_action_pressed("light"), "a new press");
    }

    #[test]
    fn gamepad_events_that_waited_for_the_focus_are_not_presses() {
        let mut map = InputMap::default();
        map.bind_action("light", vec![InputBinding::Gamepad(GamepadButton::South)]);
        let mut input = InputState::with_map(map);
        let south = || HashSet::from([GamepadButton::South]);
        input.set_focused(false);
        input.set_focused(true);

        // The player pressed, released and pressed the button before this frame, and holds it.
        input.set_waiting_gamepad_state(south(), HashMap::new());
        input.set_waiting_gamepad_state(HashSet::new(), HashMap::new());
        input.set_waiting_gamepad_state(south(), HashMap::new());
        input.set_gamepad_state(south(), HashMap::new());

        for _ in 0..3 {
            input.evaluate_frame();
            assert!(!input.is_action_pressed("light"));
        }
    }
}
