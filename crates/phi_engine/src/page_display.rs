use phi_render::{DisplaySupport, WindowMode};

/// The browser gives each frame and has the monitors, so a page can change no display value.
pub(crate) fn page_display() -> DisplaySupport {
    DisplaySupport {
        window_modes: vec![WindowMode::Windowed],
        modes: false,
        sizes: false,
        monitors: false,
        vsync: false,
        frame_limit: false,
    }
}
