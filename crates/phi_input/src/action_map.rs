use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::devices::{GamepadAxis, GamepadButton, KeyCode, MouseButton};
use crate::stick_direction::StickDirection;

/// A single digital input source that can trigger a named game action or axis direction.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(
    tag = "device",
    content = "code",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum InputBinding {
    Key(KeyCode),
    Mouse(MouseButton),
    Gamepad(GamepadButton),
    GamepadStick(StickDirection),
}

/// Configuration for a continuous 1D input axis (e.g., `"move_x"`, `"turn"`, `"throttle"`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AxisConfig {
    #[serde(default)]
    pub positive: Vec<InputBinding>,
    #[serde(default)]
    pub negative: Vec<InputBinding>,
    #[serde(default)]
    pub gamepad_axis: Option<GamepadAxis>,
    #[serde(default)]
    pub invert_gamepad_axis: bool,
    #[serde(default = "default_deadzone")]
    pub deadzone: f32,
}

fn default_deadzone() -> f32 {
    0.15
}

/// Data-driven Input Action Map (analogous to Godot's `InputMap` / Unity's `InputActionAsset`).
///
/// The engine never hardcodes game-specific verbs like "fire" or "jump" — each game defines
/// its own actions and axes in `phi.toml` (or programmatically via `InputMap`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputMap {
    #[serde(default)]
    pub actions: HashMap<String, Vec<InputBinding>>,
    #[serde(default)]
    pub axes: HashMap<String, AxisConfig>,
    /// The names of actions and axes for a player, such as "Move left and right" for
    /// `move_x`. Tools that show the controls use them. The game does not read them.
    #[serde(default)]
    pub labels: HashMap<String, String>,
}

impl InputMap {
    pub fn bind_action(
        &mut self,
        name: impl Into<String>,
        bindings: Vec<InputBinding>,
    ) -> &mut Self {
        self.actions.insert(name.into(), bindings);
        self
    }

    pub fn bind_axis(&mut self, name: impl Into<String>, config: AxisConfig) -> &mut Self {
        self.axes.insert(name.into(), config);
        self
    }
}
