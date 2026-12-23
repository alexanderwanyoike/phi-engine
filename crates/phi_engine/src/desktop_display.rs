use phi_render::{DisplaySupport, WindowMode};

/// The display values that a desktop window can change now.
pub(crate) fn desktop_display(exclusive_fullscreen: bool) -> DisplaySupport {
    let mut window_modes = vec![WindowMode::Windowed, WindowMode::Borderless];
    if exclusive_fullscreen {
        window_modes.push(WindowMode::Fullscreen);
    }
    DisplaySupport {
        window_modes,
        // The host turns `modes` on when it has a list of modes.
        modes: false,
        sizes: true,
        // Both need the monitors of now, and on Wayland no window can select its monitor.
        monitors: exclusive_fullscreen,
        vsync: true,
        frame_limit: true,
    }
}

#[cfg(test)]
mod tests {
    use phi_render::WindowMode;

    use super::desktop_display;

    #[test]
    fn a_window_with_no_exclusive_fullscreen_does_not_offer_it() {
        assert_eq!(
            desktop_display(false).window_modes,
            [WindowMode::Windowed, WindowMode::Borderless]
        );
        assert!(desktop_display(true)
            .window_modes
            .contains(&WindowMode::Fullscreen));
    }
}
