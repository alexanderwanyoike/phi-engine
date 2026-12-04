use phi_render::WindowMode;

/// The window mode after the system or the player changed the fullscreen state of the window,
/// for example with the green button of macOS or a key of the window manager.
pub(crate) fn window_mode_now(applied: WindowMode, fullscreen: bool) -> WindowMode {
    match (applied, fullscreen) {
        (WindowMode::Windowed, true) => WindowMode::Borderless,
        (WindowMode::Borderless | WindowMode::Fullscreen, false) => WindowMode::Windowed,
        (mode, _) => mode,
    }
}

#[cfg(test)]
mod tests {
    use phi_render::WindowMode;

    use super::window_mode_now;

    #[test]
    fn a_window_that_the_system_made_fullscreen_is_borderless() {
        assert_eq!(
            window_mode_now(WindowMode::Windowed, true),
            WindowMode::Borderless
        );
    }

    #[test]
    fn a_fullscreen_window_that_the_system_made_a_window_is_windowed() {
        for mode in [WindowMode::Borderless, WindowMode::Fullscreen] {
            assert_eq!(
                window_mode_now(mode, false),
                WindowMode::Windowed,
                "{mode:?}"
            );
        }
    }

    #[test]
    fn a_window_that_did_not_change_keeps_its_mode() {
        // The host uses borderless fullscreen when the display has no video mode for
        // exclusive fullscreen, so a fullscreen window stays fullscreen.
        for mode in [WindowMode::Borderless, WindowMode::Fullscreen] {
            assert_eq!(window_mode_now(mode, true), mode, "{mode:?}");
        }
        assert_eq!(
            window_mode_now(WindowMode::Windowed, false),
            WindowMode::Windowed
        );
    }
}
