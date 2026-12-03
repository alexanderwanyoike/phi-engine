use serde::{Deserialize, Serialize};

use crate::devices::GamepadAxis;

/// A direction of a gamepad stick, so that a stick can press an action, as the D-pad does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum StickDirection {
    LeftStickUp,
    LeftStickDown,
    LeftStickLeft,
    LeftStickRight,
    RightStickUp,
    RightStickDown,
    RightStickLeft,
    RightStickRight,
}

impl StickDirection {
    /// The axis of the direction, and the sign of the axis values in the direction.
    /// gilrs gives a positive Y value when the player pushes the stick up.
    pub fn axis(self) -> (GamepadAxis, f32) {
        match self {
            Self::LeftStickUp => (GamepadAxis::LeftStickY, 1.0),
            Self::LeftStickDown => (GamepadAxis::LeftStickY, -1.0),
            Self::LeftStickLeft => (GamepadAxis::LeftStickX, -1.0),
            Self::LeftStickRight => (GamepadAxis::LeftStickX, 1.0),
            Self::RightStickUp => (GamepadAxis::RightStickY, 1.0),
            Self::RightStickDown => (GamepadAxis::RightStickY, -1.0),
            Self::RightStickLeft => (GamepadAxis::RightStickX, -1.0),
            Self::RightStickRight => (GamepadAxis::RightStickX, 1.0),
        }
    }

    /// The other axis of the same stick.
    pub fn cross_axis(self) -> GamepadAxis {
        match self.axis().0 {
            GamepadAxis::LeftStickX => GamepadAxis::LeftStickY,
            GamepadAxis::LeftStickY => GamepadAxis::LeftStickX,
            GamepadAxis::RightStickX => GamepadAxis::RightStickY,
            GamepadAxis::RightStickY => GamepadAxis::RightStickX,
        }
    }
}
