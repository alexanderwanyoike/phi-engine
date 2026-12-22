use phi_render::WindowMode;
use winit::monitor::VideoModeHandle;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Fullscreen, Window};

use crate::video_mode::current_video_mode;

/// The fullscreen state of the window for a window mode.
pub(crate) fn fullscreen(window: &Window, mode: WindowMode) -> Option<Fullscreen> {
    match mode {
        WindowMode::Windowed => None,
        WindowMode::Borderless => Some(Fullscreen::Borderless(None)),
        WindowMode::Fullscreen => Some(exclusive_video_mode(window).map_or_else(
            || {
                tracing::info!("The display has no video mode for exclusive fullscreen, so the window uses borderless fullscreen");
                Fullscreen::Borderless(None)
            },
            Fullscreen::Exclusive,
        )),
    }
}

/// winit ignores exclusive fullscreen on Wayland.
pub(crate) fn has_exclusive_fullscreen(window: &Window) -> bool {
    !matches!(
        window.window_handle().map(|handle| handle.as_raw()),
        Ok(RawWindowHandle::Wayland(_))
    )
}

/// The video mode for exclusive fullscreen on the display of the window.
fn exclusive_video_mode(window: &Window) -> Option<VideoModeHandle> {
    if !has_exclusive_fullscreen(window) {
        return None;
    }
    let monitor = window.current_monitor()?;
    current_video_mode(
        monitor.video_modes(),
        monitor.size(),
        monitor.refresh_rate_millihertz(),
    )
}
