use phi_input::{GamepadButton, InputBinding, InputMap, KeyCode, StickDirection};

/// The actions that move the focus and press elements, and the pause action. Tab is never
/// one of their keys, so that the player can always move the focus out of a page canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Back,
    Pause,
}

impl UiAction {
    pub const ALL: [Self; 7] = [
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Accept,
        Self::Back,
        Self::Pause,
    ];

    /// The name of the action in `phi.toml` and in the scripts.
    pub fn name(self) -> &'static str {
        match self {
            Self::Up => "ui_up",
            Self::Down => "ui_down",
            Self::Left => "ui_left",
            Self::Right => "ui_right",
            Self::Accept => "ui_accept",
            Self::Back => "ui_back",
            Self::Pause => "pause",
        }
    }

    /// The names of all the actions.
    pub fn names() -> [&'static str; 7] {
        Self::ALL.map(Self::name)
    }

    /// Binds each action that the map does not bind to its default keys and buttons, so
    /// that a game can bind its own keys in `phi.toml`.
    pub fn bind_missing(map: &mut InputMap) {
        for action in Self::ALL {
            map.actions
                .entry(action.name().to_owned())
                .or_insert_with(|| action.default_bindings());
        }
    }

    fn default_bindings(self) -> Vec<InputBinding> {
        use InputBinding::{Gamepad, GamepadStick, Key};
        match self {
            Self::Up => vec![
                Key(KeyCode::Up),
                Gamepad(GamepadButton::DPadUp),
                GamepadStick(StickDirection::LeftStickUp),
            ],
            Self::Down => vec![
                Key(KeyCode::Down),
                Gamepad(GamepadButton::DPadDown),
                GamepadStick(StickDirection::LeftStickDown),
            ],
            Self::Left => vec![
                Key(KeyCode::Left),
                Gamepad(GamepadButton::DPadLeft),
                GamepadStick(StickDirection::LeftStickLeft),
            ],
            Self::Right => vec![
                Key(KeyCode::Right),
                Gamepad(GamepadButton::DPadRight),
                GamepadStick(StickDirection::LeftStickRight),
            ],
            Self::Accept => vec![
                Key(KeyCode::Enter),
                Key(KeyCode::Space),
                Gamepad(GamepadButton::South),
            ],
            Self::Back => vec![Key(KeyCode::Escape), Gamepad(GamepadButton::East)],
            Self::Pause => vec![Key(KeyCode::Escape), Gamepad(GamepadButton::Start)],
        }
    }
}
