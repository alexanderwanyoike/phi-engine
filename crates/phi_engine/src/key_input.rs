use phi_core::World;
#[cfg(not(target_arch = "wasm32"))]
use phi_input::Cursor;
use phi_input::InputState;
use phi_render::FrameStatsOverlay;
use phi_scene::PostProcessSettings;
use winit::keyboard::KeyCode as WinitKey;

use crate::key_map::map_winit_key;

/// Gives a key press or release of the window to the game. Escape is the pause action of the
/// game, so the window closes only with its close button or `Game.quit()`.
///
/// A key that the player holds while the window gets the focus is not a new press. If it was,
/// one press on a button that changes the video mode could also press the next button, because
/// that change takes the focus for a moment. winit makes a synthetic press for such a key, and
/// on X11 the first repeat after it has no mark. A browser sends only the repeats.
pub(crate) fn key_input(
    world: &mut World,
    code: WinitKey,
    pressed: bool,
    repeat: bool,
    synthetic: bool,
) {
    #[cfg(not(target_arch = "wasm32"))]
    if code == WinitKey::Escape && pressed && !repeat && !synthetic {
        if let Some(cursor) = world.get_resource_mut::<Cursor>() {
            cursor.lock_ended();
        }
    }
    if code == WinitKey::F3 {
        if pressed && !repeat && !synthetic {
            world.resource_or_default::<FrameStatsOverlay>().toggle();
        }
        return;
    }
    if pressed && (code == WinitKey::Equal || code == WinitKey::Minus) {
        if let Some(pp) = world.get_resource_mut::<PostProcessSettings>() {
            let delta = if code == WinitKey::Equal { 0.1 } else { -0.1 };
            pp.bloom_intensity = (pp.bloom_intensity + delta).clamp(0.0, 2.0);
            tracing::info!(bloom = pp.bloom_intensity, "Adjusted bloom intensity");
        }
    }
    if let Some(mapped) = map_winit_key(code) {
        if let Some(input) = world.get_resource_mut::<InputState>() {
            if !pressed {
                input.set_key(mapped, false);
            } else if synthetic {
                input.ignore_held_key(mapped);
            } else if !repeat {
                input.set_key(mapped, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_core::{App, PauseReason, Time};
    use phi_input::{InputPlugin, InputState, KeyCode};
    use phi_ui::UiPlugin;
    use winit::keyboard::KeyCode as WinitKey;

    use super::key_input;

    #[test]
    fn f3_toggles_the_overlay_on_press_but_not_repeat_or_release() {
        use phi_render::FrameStatsOverlay;

        let mut app = App::new();
        let visible = |app: &App| {
            app.world
                .get_resource::<FrameStatsOverlay>()
                .is_some_and(FrameStatsOverlay::visible)
        };
        assert!(!visible(&app));
        key_input(&mut app.world, WinitKey::F3, true, false, false);
        assert!(visible(&app));
        key_input(&mut app.world, WinitKey::F3, true, true, false);
        assert!(visible(&app));
        key_input(&mut app.world, WinitKey::F3, false, false, false);
        assert!(visible(&app));
        key_input(&mut app.world, WinitKey::F3, true, false, false);
        assert!(!visible(&app));
    }

    #[test]
    fn f3_does_not_toggle_when_focus_reconciles_held_keys() {
        use phi_render::FrameStatsOverlay;

        let mut app = App::new();
        key_input(&mut app.world, WinitKey::F3, true, false, true);
        assert!(
            !app.world
                .resource_or_default::<FrameStatsOverlay>()
                .visible(),
            "a synthetic focus event must not toggle the overlay"
        );
    }

    #[test]
    fn the_plus_and_minus_keys_reach_the_game_and_do_not_change_the_bloom() {
        use phi_scene::PostProcessSettings;

        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        app.world.insert_resource(PostProcessSettings::default());
        let bloom = |app: &App| {
            let settings = app.world.get_resource::<PostProcessSettings>().unwrap();
            settings.bloom_intensity
        };
        let before = bloom(&app);

        key_input(&mut app.world, WinitKey::Equal, true, false, false);
        assert_eq!(bloom(&app), before, "the plus key");
        key_input(&mut app.world, WinitKey::Minus, true, false, false);
        assert_eq!(bloom(&app), before, "the minus key");

        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(input.is_key_down(KeyCode::Plus));
        assert!(input.is_key_down(KeyCode::Minus));
    }

    #[test]
    fn a_key_held_during_a_focus_change_counts_again_only_after_a_new_press() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        let is_down = |app: &App| {
            let input = app.world.get_resource::<InputState>().unwrap();
            input.is_key_down(KeyCode::Enter)
        };
        key_input(&mut app.world, WinitKey::Enter, true, false, false);
        assert!(is_down(&app));

        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_focused(false);
        input.set_focused(true);
        key_input(&mut app.world, WinitKey::Enter, true, false, true);
        assert!(!is_down(&app), "the press that winit makes for a held key");
        key_input(&mut app.world, WinitKey::Enter, true, false, false);
        assert!(!is_down(&app), "the first repeat, which has no mark");

        key_input(&mut app.world, WinitKey::Enter, false, false, false);
        key_input(&mut app.world, WinitKey::Enter, true, false, false);
        app.tick(1.0 / 60.0);
        assert!(is_down(&app), "a new press");
    }

    #[test]
    fn a_held_key_is_not_a_press_when_its_synthetic_press_comes_before_the_focus() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_focused(false);

        // Windows sends the events in this order.
        key_input(&mut app.world, WinitKey::Enter, true, false, true);
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_focused(true);
        key_input(&mut app.world, WinitKey::Enter, true, false, false);

        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(!input.is_key_down(KeyCode::Enter));
    }

    #[test]
    fn a_repeat_is_not_a_press() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());

        key_input(&mut app.world, WinitKey::Enter, true, true, false);

        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(!input.is_key_down(KeyCode::Enter));
    }

    #[test]
    fn escape_gives_the_pause_action_and_does_not_close_the_window() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default()).add_plugin(UiPlugin);

        key_input(&mut app.world, WinitKey::Escape, true, false, false);
        app.tick(1.0 / 60.0);

        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(input.is_action_pressed("pause"));
        let time = app.world.get_resource::<Time>().unwrap();
        assert_eq!(time.paused, Some(PauseReason::Game));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn escape_releases_a_locked_cursor_but_still_pauses_the_game() {
        use phi_input::{Cursor, CursorMode, CursorState};

        let mut app = App::new();
        app.add_plugin(InputPlugin::default()).add_plugin(UiPlugin);
        let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        assert!(cursor.take_lock_request());
        cursor.lock_started();

        key_input(&mut app.world, WinitKey::Escape, true, true, false);
        assert_eq!(
            app.world.get_resource::<Cursor>().unwrap().state(),
            CursorState::Locked
        );
        key_input(&mut app.world, WinitKey::Escape, true, false, false);
        app.tick(1.0 / 60.0);

        let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
        assert_eq!(cursor.mode(), CursorMode::Locked);
        assert_eq!(cursor.state(), CursorState::Pending);
        assert!(!cursor.take_lock_request());
        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(input.is_key_down(KeyCode::Escape));
        assert!(input.is_action_pressed("pause"));
        let time = app.world.get_resource::<Time>().unwrap();
        assert_eq!(time.paused, Some(PauseReason::Game));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn escape_after_the_locking_click_still_gives_the_pause_action() {
        use phi_input::{Cursor, CursorMode, CursorState, InputBinding, MouseButton};

        let mut app = App::new();
        app.add_plugin(InputPlugin::default()).add_plugin(UiPlugin);
        let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        assert!(cursor.take_lock_request());
        cursor.lock_started();

        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input
            .map
            .bind_action("fire", vec![InputBinding::Mouse(MouseButton::Left)]);
        input.set_mouse_button(MouseButton::Left, true);
        input.hold_back_next_frame();
        key_input(&mut app.world, WinitKey::Escape, true, false, false);
        app.tick(1.0 / 60.0);

        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(!input.is_action_pressed("fire"));
        assert!(input.is_action_just_pressed("pause"));
        assert_eq!(
            app.world.get_resource::<Cursor>().unwrap().state(),
            CursorState::Pending
        );
        assert_eq!(
            app.world.get_resource::<Time>().unwrap().paused,
            Some(PauseReason::Game)
        );
    }
}
