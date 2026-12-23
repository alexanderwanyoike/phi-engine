use std::iter;

use phi_render::{DisplaySupport, WindowMode};

/// The browser gives each frame and has the monitors, so a page can change only its window mode.
pub(crate) fn page_display(permits_fullscreen: bool) -> DisplaySupport {
    let fullscreen = permits_fullscreen.then_some(WindowMode::Fullscreen);
    DisplaySupport {
        window_modes: iter::once(WindowMode::Windowed).chain(fullscreen).collect(),
        modes: false,
        sizes: false,
        monitors: false,
        vsync: false,
        frame_limit: false,
    }
}
