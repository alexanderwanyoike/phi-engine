use serde::{Deserialize, Serialize};

/// Engine-owned platform-independent keyboard keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum KeyCode {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Digit0, Digit1, Digit2, Digit3, Digit4,
    Digit5, Digit6, Digit7, Digit8, Digit9,
    Up, Down, Left, Right,
    Space, Shift, Control, Alt, Tab, Enter, Escape, Backspace,
    Plus, Minus,
}

impl KeyCode {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "a" => Some(Self::A), "b" => Some(Self::B), "c" => Some(Self::C),
            "d" => Some(Self::D), "e" => Some(Self::E), "f" => Some(Self::F),
            "g" => Some(Self::G), "h" => Some(Self::H), "i" => Some(Self::I),
            "j" => Some(Self::J), "k" => Some(Self::K), "l" => Some(Self::L),
            "m" => Some(Self::M), "n" => Some(Self::N), "o" => Some(Self::O),
            "p" => Some(Self::P), "q" => Some(Self::Q), "r" => Some(Self::R),
            "s" => Some(Self::S), "t" => Some(Self::T), "u" => Some(Self::U),
            "v" => Some(Self::V), "w" => Some(Self::W), "x" => Some(Self::X),
            "y" => Some(Self::Y), "z" => Some(Self::Z),
            "0" | "digit0" => Some(Self::Digit0), "1" | "digit1" => Some(Self::Digit1),
            "2" | "digit2" => Some(Self::Digit2), "3" | "digit3" => Some(Self::Digit3),
            "4" | "digit4" => Some(Self::Digit4), "5" | "digit5" => Some(Self::Digit5),
            "6" | "digit6" => Some(Self::Digit6), "7" | "digit7" => Some(Self::Digit7),
            "8" | "digit8" => Some(Self::Digit8), "9" | "digit9" => Some(Self::Digit9),
            "up" | "arrowup" => Some(Self::Up),
            "down" | "arrowdown" => Some(Self::Down),
            "left" | "arrowleft" => Some(Self::Left),
            "right" | "arrowright" => Some(Self::Right),
            "space" => Some(Self::Space),
            "shift" => Some(Self::Shift),
            "ctrl" | "control" => Some(Self::Control),
            "alt" => Some(Self::Alt),
            "tab" => Some(Self::Tab),
            "enter" | "return" => Some(Self::Enter),
            "esc" | "escape" => Some(Self::Escape),
            "backspace" => Some(Self::Backspace),
            "plus" | "equal" => Some(Self::Plus),
            "minus" => Some(Self::Minus),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum GamepadButton {
    South,
    East,
    West,
    North,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    Start,
    Select,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum GamepadAxis {
    LeftStickX,
    LeftStickY,
    RightStickX,
    RightStickY,
}
