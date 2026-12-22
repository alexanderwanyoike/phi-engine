use phi_render::{DisplaySupport, WindowMode};

/// The display values that a desktop window can change now.
pub(crate) fn desktop_display(exclusive_fullscreen: bool) -> DisplaySupport {
    let mut window_modes = vec![WindowMode::Windowed, WindowMode::Borderless];
    if exclusive_fullscreen {
        window_modes.push(WindowMode::Fullscreen);
    }
    DisplaySupport {
        window_modes,
        // The window host has no list of modes or monitors, and does not set the window size.
        modes: false,
        sizes: false,
        monitors: false,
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
