//! Data-driven input plugin supporting raw keyboard/mouse/gamepad queries,
//! per-game `InputMap` action/axis bindings (Godot/Unity style), and synthetic playtest overrides.

mod action_map;
mod devices;
mod gamepad;
mod state;

pub use action_map::{AxisConfig, InputBinding, InputMap};
pub use devices::{GamepadAxis, GamepadButton, KeyCode, MouseButton};
pub use state::{InputSnapshot, InputState};

use phi_core::{App, PauseReason, Plugin, Stage, Time};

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

        app.insert_resource(gamepad::GamepadBackend::new());
        app.add_system(Stage::PreUpdate, |world| {
            // gilrs reads the gamepads also while the window has no focus, and such a window
            // gets no input.
            let focus_paused = world
                .get_resource::<Time>()
                .is_some_and(|time| time.paused == Some(PauseReason::Focus));
            let mut backend = world.remove_resource::<gamepad::GamepadBackend>();
            if let (Some(b), Some(input)) =
                (backend.as_mut(), world.get_resource_mut::<InputState>())
            {
                if !focus_paused {
                    b.poll(input);
                }
                input.evaluate_frame();
            }
            if let Some(b) = backend {
                world.insert_resource(b);
            }
        });

        app.add_system(Stage::PostUpdate, |world| {
            if let Some(input) = world.get_resource_mut::<InputState>() {
                input.end_frame();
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
        assert!(input.is_action_pressed("light"));
    }
}
