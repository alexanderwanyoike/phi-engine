use phi_core::{PauseReason, Time, World};
#[cfg(not(target_arch = "wasm32"))]
use phi_input::Cursor;
use phi_input::InputState;

/// Pauses the game while its window is hidden or has lost the focus, and resumes the game when
/// the window is visible and has the focus again. It resumes only its own pause, so a game
/// pause stays until a script resumes it. Under remote control, it only releases the input.
pub(crate) struct FocusPause {
    /// winit sends `Focused(false)` for a new window without the focus, as in Xvfb without a
    /// window manager. Such a window did not lose the focus, so the game runs in it.
    had_focus: bool,
    focused: bool,
    visible: bool,
    pauses_game: bool,
}

impl Default for FocusPause {
    fn default() -> Self {
        Self {
            had_focus: false,
            focused: false,
            visible: true,
            pauses_game: true,
        }
    }
}

impl FocusPause {
    /// For a game that another program steps: an RPC client with `phi run --rpc`, or the hooks
    /// of a browser test. A lost focus only releases the input.
    #[cfg(any(
        feature = "live_tools",
        all(target_arch = "wasm32", feature = "test_hooks")
    ))]
    pub(crate) fn remote_controlled() -> Self {
        Self {
            pauses_game: false,
            ..Self::default()
        }
    }

    pub(crate) fn set_focused(&mut self, world: &mut World, focused: bool) {
        self.had_focus |= focused;
        self.focused = focused;
        self.apply(world);
    }

    pub(crate) fn set_visible(&mut self, world: &mut World, visible: bool) {
        self.visible = visible;
        self.apply(world);
    }

    /// True when the pulses can play. On the desktop, the window must be visible and have the
    /// focus. A window that never had the focus counts as focused for the game, but not here, so
    /// that a game in Xvfb, as agents and tests run it, does not shake a real gamepad on the same
    /// computer. A page uses the focus of the game, because a player can start a browser game
    /// with only the gamepad. The browser shows a gamepad to a page only after a press on it
    /// while the page is visible, and it refuses an effect on a hidden page.
    pub(crate) fn has_window_focus(&self) -> bool {
        if cfg!(target_arch = "wasm32") {
            self.has_focus()
        } else {
            self.visible && self.focused
        }
    }

    /// The focus for the game. A window that never had the focus counts as focused.
    fn has_focus(&self) -> bool {
        self.visible && (self.focused || !self.had_focus)
    }

    fn apply(&self, world: &mut World) {
        let has_focus = self.has_focus();
        if let Some(input) = world.get_resource_mut::<InputState>() {
            input.set_focused(has_focus);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !has_focus {
            if let Some(cursor) = world.get_resource_mut::<Cursor>() {
                cursor.lock_ended();
            }
        }
        if !self.pauses_game {
            return;
        }
        let time = world.resource_or_default::<Time>();
        if has_focus {
            if time.paused == Some(PauseReason::Focus) {
                time.resume();
            }
        } else if matches!(time.paused, None | Some(PauseReason::Loading)) {
            time.paused = Some(PauseReason::Focus);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use phi_core::{PauseReason, Time, World};
    use phi_input::{
        GamepadAxis, GamepadButton, InputBinding, InputMap, InputState, KeyCode, MouseButton,
    };

    use super::FocusPause;

    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(Time::default());
        world.insert_resource(InputState::default());
        world
    }

    fn paused(world: &World) -> Option<PauseReason> {
        world.get_resource::<Time>().unwrap().paused
    }

    fn set_paused(world: &mut World, paused: Option<PauseReason>) {
        world.get_resource_mut::<Time>().unwrap().paused = paused;
    }

    /// The focus pause of a window that got the focus.
    fn focused_window(world: &mut World) -> FocusPause {
        let mut focus = FocusPause::default();
        focus.set_focused(world, true);
        focus
    }

    #[test]
    fn a_lost_focus_releases_the_keys_and_buttons_and_pauses_for_focus() {
        let mut world = world();
        let input = world.get_resource_mut::<InputState>().unwrap();
        input.set_key(KeyCode::D, true);
        input.set_mouse_button(MouseButton::Left, true);
        let mut focus = focused_window(&mut world);

        focus.set_focused(&mut world, false);

        let input = world.get_resource::<InputState>().unwrap();
        assert!(!input.is_key_down(KeyCode::D));
        assert!(!input.is_mouse_down(MouseButton::Left));
        assert_eq!(paused(&world), Some(PauseReason::Focus));
    }

    #[test]
    fn a_lost_focus_releases_the_gamepad() {
        let mut world = world();
        let mut map = InputMap::default();
        map.bind_action("light", vec![InputBinding::Gamepad(GamepadButton::South)]);
        world.insert_resource(InputState::with_map(map));
        let input = world.get_resource_mut::<InputState>().unwrap();
        input.set_gamepad_state(
            HashSet::from([GamepadButton::South]),
            HashMap::from([(GamepadAxis::LeftStickX, 1.0)]),
        );
        let mut focus = focused_window(&mut world);

        focus.set_focused(&mut world, false);

        let input = world.get_resource_mut::<InputState>().unwrap();
        input.evaluate_frame();
        assert!(!input.is_action_pressed("light"));
        assert_eq!(input.gamepad_axis(GamepadAxis::LeftStickX), 0.0);
    }

    #[test]
    fn a_lost_focus_during_a_game_pause_keeps_the_gamepad_released() {
        let mut world = world();
        let mut map = InputMap::default();
        map.bind_action("light", vec![InputBinding::Gamepad(GamepadButton::South)]);
        world.insert_resource(InputState::with_map(map));
        set_paused(&mut world, Some(PauseReason::Game));
        let mut focus = focused_window(&mut world);

        focus.set_focused(&mut world, false);

        // The gamepad backend gives the pad state again in the next frame.
        let input = world.get_resource_mut::<InputState>().unwrap();
        input.set_gamepad_state(HashSet::from([GamepadButton::South]), HashMap::new());
        input.evaluate_frame();
        assert!(!input.is_action_pressed("light"));
    }

    #[cfg(feature = "live_tools")]
    #[test]
    fn a_remote_controlled_window_releases_the_input_but_does_not_pause() {
        let mut world = world();
        world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_key(KeyCode::D, true);
        let mut focus = FocusPause::remote_controlled();
        focus.set_focused(&mut world, true);

        focus.set_focused(&mut world, false);
        focus.set_visible(&mut world, false);

        assert!(!world
            .get_resource::<InputState>()
            .unwrap()
            .is_key_down(KeyCode::D));
        assert_eq!(paused(&world), None);
    }

    #[cfg(feature = "live_tools")]
    #[test]
    fn a_remote_controlled_window_keeps_a_game_pause() {
        let mut world = world();
        set_paused(&mut world, Some(PauseReason::Game));
        let mut focus = FocusPause::remote_controlled();
        focus.set_focused(&mut world, true);

        focus.set_focused(&mut world, false);
        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }

    #[test]
    fn the_focus_resumes_a_focus_pause() {
        let mut world = world();
        let mut focus = focused_window(&mut world);
        focus.set_focused(&mut world, false);

        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), None);
    }

    #[test]
    fn a_hidden_window_pauses_until_it_is_visible_and_has_the_focus() {
        let mut world = world();
        let mut focus = focused_window(&mut world);

        focus.set_visible(&mut world, false);
        assert_eq!(paused(&world), Some(PauseReason::Focus));
        focus.set_focused(&mut world, false);
        focus.set_visible(&mut world, true);
        assert_eq!(paused(&world), Some(PauseReason::Focus));
        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), None);
    }

    #[test]
    fn a_new_window_without_the_focus_does_not_pause() {
        let mut world = world();
        let mut focus = FocusPause::default();

        focus.set_focused(&mut world, false);

        assert_eq!(paused(&world), None);
    }

    #[test]
    fn a_lost_focus_keeps_the_reason_of_a_game_pause() {
        let mut world = world();
        set_paused(&mut world, Some(PauseReason::Game));
        let mut focus = focused_window(&mut world);

        focus.set_focused(&mut world, false);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }

    #[test]
    fn the_focus_does_not_resume_a_game_pause() {
        let mut world = world();
        set_paused(&mut world, Some(PauseReason::Game));
        let mut focus = focused_window(&mut world);
        focus.set_focused(&mut world, false);

        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }

    #[test]
    fn a_game_pause_during_a_focus_pause_stays_after_the_focus_comes_back() {
        let mut world = world();
        let mut focus = focused_window(&mut world);
        focus.set_focused(&mut world, false);
        set_paused(&mut world, Some(PauseReason::Game));

        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn losing_focus_ends_the_lock_and_regaining_focus_does_not_request_it() {
        use phi_input::{Cursor, CursorMode, CursorState};

        let mut world = world();
        let mut focus = focused_window(&mut world);
        let cursor = world.resource_or_default::<Cursor>();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        assert!(cursor.take_lock_request());
        cursor.lock_started();

        focus.set_focused(&mut world, false);
        let cursor = world.get_resource::<Cursor>().unwrap();
        assert_eq!(cursor.mode(), CursorMode::Locked);
        assert_eq!(cursor.state(), CursorState::Pending);
        assert_eq!(paused(&world), Some(PauseReason::Focus));

        focus.set_focused(&mut world, true);
        assert_eq!(paused(&world), None);
        let cursor = world.get_resource_mut::<Cursor>().unwrap();
        assert_eq!(cursor.state(), CursorState::Pending);
        assert!(!cursor.take_lock_request());
        cursor.try_lock_again();
        assert!(cursor.take_lock_request());
    }

    #[test]
    fn focus_pause_takes_priority_over_a_loading_pause() {
        let mut world = world();
        let mut focus = focused_window(&mut world);
        world.resource_or_default::<Time>().set_loading(true);
        focus.set_focused(&mut world, false);
        assert_eq!(paused(&world), Some(PauseReason::Focus));
        focus.set_focused(&mut world, true);
        assert_eq!(paused(&world), Some(PauseReason::Loading));
        world.resource_or_default::<Time>().set_loading(false);
        assert_eq!(paused(&world), None);
    }
}
