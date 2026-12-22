use phi_render::{DisplaySupport, WindowMode};

/// The display values that a desktop window can change now.
pub(crate) fn desktop_display(exclusive_fullscreen: bool) -> DisplaySupport {
    let mut window_modes = vec![WindowMode::Windowed, WindowMode::Borderless];
    if exclusive_fullscreen {
        window_modes.push(WindowMode::Fullscreen);
    }
    DisplaySupport {
        window_modes,
        // The host turns `modes` on when it has a list of modes. It cannot change the size or the
        // monitor of the window.
        modes: false,
        sizes: false,
        monitors: false,
        vsync: true,
        frame_limit: true,
    }
}

#[cfg(test)]
mod tests {
    use phi_render::{Confirm, DisplayControl, DisplayPatch, WindowMode};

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

    #[test]
    fn a_window_refuses_a_monitor_because_the_host_cannot_move_it() {
        let mut control = DisplayControl::default();
        let monitor = Some(control.monitors()[0].id.clone());
        control.use_window_host(desktop_display(true));
        let patch = DisplayPatch {
            monitor,
            ..DisplayPatch::default()
        };

        let error = control.apply(&patch, Confirm::default()).unwrap_err();

        assert_eq!(error.to_string(), "the display cannot change monitor here");
    }
}
