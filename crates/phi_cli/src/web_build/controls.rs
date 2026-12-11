use phi_engine::input::{
    AxisConfig, GamepadAxis, GamepadButton, InputBinding, InputMap, KeyCode, MouseButton,
    StickDirection,
};

/// One action or axis of the input map, with the names of its inputs for a player.
#[derive(Debug, PartialEq, Eq)]
pub struct Control {
    pub name: String,
    pub keyboard_and_mouse: Vec<&'static str>,
    pub gamepad: Vec<&'static str>,
}

/// The actions and axes of the input map, in name order.
pub fn controls(map: &InputMap) -> Vec<Control> {
    let actions = map
        .actions
        .iter()
        .map(|(name, bindings)| control(player_name(map, name), bindings.iter(), None));
    let axes = map
        .axes
        .iter()
        .map(|(name, axis)| axis_control(player_name(map, name), axis));
    let mut controls: Vec<Control> = actions.chain(axes).collect();
    controls.sort_by(|a, b| a.name.cmp(&b.name));
    controls
}

/// The negative inputs come first, as in "A, D" for left and right.
fn axis_control(name: String, axis: &AxisConfig) -> Control {
    control(
        name,
        axis.negative.iter().chain(&axis.positive),
        axis.gamepad_axis,
    )
}

fn control<'a>(
    name: String,
    bindings: impl Iterator<Item = &'a InputBinding>,
    stick: Option<GamepadAxis>,
) -> Control {
    let mut keyboard_and_mouse = Vec::new();
    let mut gamepad = Vec::new();
    for binding in bindings {
        match binding {
            InputBinding::Key(key) => keyboard_and_mouse.push(key_name(*key)),
            InputBinding::Mouse(button) => keyboard_and_mouse.push(mouse_name(*button)),
            InputBinding::Gamepad(button) => gamepad.push(button_name(*button)),
            InputBinding::GamepadStick(direction) => gamepad.push(stick_direction_name(*direction)),
        }
    }
    gamepad.extend(stick.map(stick_name));
    Control {
        name,
        keyboard_and_mouse,
        gamepad,
    }
}

/// The label of the action or axis in the map. Without a label, `move_x` becomes "Move x".
fn player_name(map: &InputMap, name: &str) -> String {
    if let Some(label) = map.labels.get(name) {
        return label.clone();
    }
    let words = name.replace('_', " ");
    let mut chars = words.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn key_name(key: KeyCode) -> &'static str {
    match key {
        KeyCode::A => "A",
        KeyCode::B => "B",
        KeyCode::C => "C",
        KeyCode::D => "D",
        KeyCode::E => "E",
        KeyCode::F => "F",
        KeyCode::G => "G",
        KeyCode::H => "H",
        KeyCode::I => "I",
        KeyCode::J => "J",
        KeyCode::K => "K",
        KeyCode::L => "L",
        KeyCode::M => "M",
        KeyCode::N => "N",
        KeyCode::O => "O",
        KeyCode::P => "P",
        KeyCode::Q => "Q",
        KeyCode::R => "R",
        KeyCode::S => "S",
        KeyCode::T => "T",
        KeyCode::U => "U",
        KeyCode::V => "V",
        KeyCode::W => "W",
        KeyCode::X => "X",
        KeyCode::Y => "Y",
        KeyCode::Z => "Z",
        KeyCode::Digit0 => "0",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        KeyCode::Digit4 => "4",
        KeyCode::Digit5 => "5",
        KeyCode::Digit6 => "6",
        KeyCode::Digit7 => "7",
        KeyCode::Digit8 => "8",
        KeyCode::Digit9 => "9",
        KeyCode::Up => "Up arrow",
        KeyCode::Down => "Down arrow",
        KeyCode::Left => "Left arrow",
        KeyCode::Right => "Right arrow",
        KeyCode::Space => "Space",
        KeyCode::Shift => "Shift",
        KeyCode::Control => "Ctrl",
        KeyCode::Alt => "Alt",
        KeyCode::Tab => "Tab",
        KeyCode::Enter => "Enter",
        KeyCode::Escape => "Esc",
        KeyCode::Backspace => "Backspace",
        KeyCode::Plus => "+",
        KeyCode::Minus => "-",
    }
}

fn mouse_name(button: MouseButton) -> &'static str {
    match button {
        MouseButton::Left => "Left mouse button",
        MouseButton::Right => "Right mouse button",
        MouseButton::Middle => "Middle mouse button",
    }
}

fn button_name(button: GamepadButton) -> &'static str {
    match button {
        GamepadButton::South => "South button",
        GamepadButton::East => "East button",
        GamepadButton::West => "West button",
        GamepadButton::North => "North button",
        GamepadButton::LeftBumper => "Left bumper",
        GamepadButton::RightBumper => "Right bumper",
        GamepadButton::LeftTrigger => "Left trigger",
        GamepadButton::RightTrigger => "Right trigger",
        GamepadButton::Start => "Start",
        GamepadButton::Select => "Select",
        GamepadButton::DPadUp => "D-pad up",
        GamepadButton::DPadDown => "D-pad down",
        GamepadButton::DPadLeft => "D-pad left",
        GamepadButton::DPadRight => "D-pad right",
    }
}

fn stick_name(axis: GamepadAxis) -> &'static str {
    match axis {
        GamepadAxis::LeftStickX => "Left stick, left and right",
        GamepadAxis::LeftStickY => "Left stick, up and down",
        GamepadAxis::RightStickX => "Right stick, left and right",
        GamepadAxis::RightStickY => "Right stick, up and down",
    }
}

fn stick_direction_name(direction: StickDirection) -> &'static str {
    match direction {
        StickDirection::LeftStickUp => "Left stick up",
        StickDirection::LeftStickDown => "Left stick down",
        StickDirection::LeftStickLeft => "Left stick left",
        StickDirection::LeftStickRight => "Left stick right",
        StickDirection::RightStickUp => "Right stick up",
        StickDirection::RightStickDown => "Right stick down",
        StickDirection::RightStickLeft => "Right stick left",
        StickDirection::RightStickRight => "Right stick right",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_action_and_axis_is_a_control_in_name_order_with_the_names_for_a_player() {
        let mut map = InputMap::default();
        map.bind_action(
            "light",
            vec![
                InputBinding::Key(KeyCode::Space),
                InputBinding::Gamepad(GamepadButton::South),
            ],
        );
        map.bind_action("aim", vec![InputBinding::Mouse(MouseButton::Right)]);
        map.bind_axis(
            "move_forward",
            AxisConfig {
                positive: vec![InputBinding::Key(KeyCode::Up)],
                negative: vec![
                    InputBinding::Key(KeyCode::Down),
                    InputBinding::Gamepad(GamepadButton::DPadDown),
                ],
                gamepad_axis: Some(GamepadAxis::LeftStickY),
                ..AxisConfig::default()
            },
        );

        assert_eq!(
            controls(&map),
            [
                Control {
                    name: "Aim".to_owned(),
                    keyboard_and_mouse: vec!["Right mouse button"],
                    gamepad: vec![],
                },
                Control {
                    name: "Light".to_owned(),
                    keyboard_and_mouse: vec!["Space"],
                    gamepad: vec!["South button"],
                },
                Control {
                    name: "Move forward".to_owned(),
                    keyboard_and_mouse: vec!["Down arrow", "Up arrow"],
                    gamepad: vec!["D-pad down", "Left stick, up and down"],
                },
            ]
        );
    }

    #[test]
    fn inversion_does_not_change_the_player_control_label() {
        let normal: InputMap = toml::from_str(
            r#"[axes.move_z]
gamepad_axis = "LeftStickY"
"#,
        )
        .unwrap();
        let inverted: InputMap = toml::from_str(
            r#"[axes.move_z]
gamepad_axis = "LeftStickY"
invert_gamepad_axis = true
"#,
        )
        .unwrap();
        assert_eq!(controls(&normal), controls(&inverted));
        assert_eq!(controls(&inverted)[0].gamepad, ["Left stick, up and down"]);
    }

    #[test]
    fn a_label_in_the_input_map_is_the_name_of_its_action_or_axis_for_a_player() {
        let map: InputMap = toml::from_str(
            r#"
            [actions]
            light = [{ device = "key", code = "Space" }]
            sprint = [{ device = "key", code = "Shift" }]

            [axes.move_x]
            positive = [{ device = "key", code = "D" }]

            [labels]
            light = "Hold to light a lamp"
            move_x = "Move left and right"
            "#,
        )
        .expect("the input map");

        let names: Vec<String> = controls(&map).into_iter().map(|c| c.name).collect();
        assert_eq!(
            names,
            ["Hold to light a lamp", "Move left and right", "Sprint"]
        );
    }

    #[test]
    fn a_stick_direction_binding_is_named_in_the_gamepad_column() {
        let mut map = InputMap::default();
        map.bind_action(
            "ui_up",
            vec![
                InputBinding::Key(KeyCode::Up),
                InputBinding::GamepadStick(StickDirection::LeftStickUp),
            ],
        );

        assert_eq!(
            controls(&map),
            [Control {
                name: "Ui up".to_owned(),
                keyboard_and_mouse: vec!["Up arrow"],
                gamepad: vec!["Left stick up"],
            }]
        );
    }
}
