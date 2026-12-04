use std::collections::BTreeSet;

use phi_engine::input::{InputBinding, InputMap, KeyCode};
use phi_engine::ui::UiAction;

use crate::dom_key_codes::dom_key_codes;

/// The `KeyboardEvent.code` values of the keys in the input map of a game and of the UI
/// actions that the game does not bind, in order. F3 is the renderer shortcut. Tab is never
/// captured, so the player can always move the focus out of the canvas.
pub(crate) fn captured_keys(game_map: &InputMap) -> Vec<String> {
    let mut map = game_map.clone();
    UiAction::bind_missing(&mut map);
    let bindings = map.actions.values().flatten().chain(
        map.axes
            .values()
            .flat_map(|axis| axis.positive.iter().chain(&axis.negative)),
    );
    let codes: BTreeSet<&str> = bindings
        .filter_map(|binding| match binding {
            InputBinding::Key(KeyCode::Tab) => None,
            InputBinding::Key(key) => Some(dom_key_codes(*key)),
            InputBinding::Mouse(_) | InputBinding::Gamepad(_) | InputBinding::GamepadStick(_) => {
                None
            }
        })
        .flatten()
        .copied()
        .chain(std::iter::once("F3"))
        .collect();
    codes.into_iter().map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use phi_engine::input::{AxisConfig, GamepadButton};

    use super::*;

    #[test]
    fn the_keys_of_actions_and_axes_are_captured_once_and_gamepads_are_not() {
        let mut map = InputMap::default();
        map.bind_action(
            "light",
            vec![
                InputBinding::Key(KeyCode::Space),
                InputBinding::Gamepad(GamepadButton::South),
            ],
        );
        map.bind_action("sprint", vec![InputBinding::Key(KeyCode::Shift)]);
        map.axes.insert(
            "move_x".to_owned(),
            AxisConfig {
                positive: vec![InputBinding::Key(KeyCode::D)],
                negative: vec![
                    InputBinding::Key(KeyCode::A),
                    InputBinding::Key(KeyCode::Space),
                ],
                ..AxisConfig::default()
            },
        );

        assert_eq!(
            captured_keys(&map),
            [
                "ArrowDown",
                "ArrowLeft",
                "ArrowRight",
                "ArrowUp",
                "Enter",
                "Escape",
                "F3",
                "KeyA",
                "KeyD",
                "ShiftLeft",
                "ShiftRight",
                "Space"
            ]
        );
    }

    #[test]
    fn tab_is_never_captured_so_that_the_player_can_leave_the_canvas() {
        let mut map = InputMap::default();
        map.bind_action(
            "next",
            vec![
                InputBinding::Key(KeyCode::Tab),
                InputBinding::Key(KeyCode::Enter),
            ],
        );

        assert!(!captured_keys(&map).contains(&"Tab".to_owned()));
    }

    #[test]
    fn the_keys_of_the_ui_actions_are_captured_so_that_a_menu_does_not_scroll_the_page() {
        assert_eq!(
            captured_keys(&InputMap::default()),
            [
                "ArrowDown",
                "ArrowLeft",
                "ArrowRight",
                "ArrowUp",
                "Enter",
                "Escape",
                "F3",
                "Space"
            ]
        );
    }
}
