use serde::{Deserialize, Serialize};

/// The kind of device that the player used last, so that a game can show the matching control help.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputDevice {
    #[default]
    Keyboard,
    Mouse,
    Gamepad,
}
