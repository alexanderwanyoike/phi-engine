//! The window mode and the video mode of a desktop window.

use std::time::Duration;

mod display_window;
mod mode_list;
mod monitor_now;
mod screen_area;
mod shown_window;
#[cfg(test)]
mod tests;

use phi_render::{
    DisplayChange, DisplayControl, DisplayMode, DisplayMonitor, DisplayValues, MonitorLists,
    WindowMode,
};
use web_time::Instant;
use winit::dpi::PhysicalSize;

use display_window::DisplayWindow;
use mode_list::{find_mode, mode_list};
use monitor_now::MonitorNow;
use screen_area::ScreenArea;
use shown_window::ShownWindow;

use crate::desktop_display::desktop_display;
use crate::video_mode::{current_video_mode, display_mode, VideoMode};
use crate::window_mode_now::window_mode_now;

/// Puts the window in the window mode and the video mode of the display control. It gives the
/// desktop its video mode back at the end, also when the game panics.
pub(crate) struct WindowModes<W: DisplayWindow> {
    window: W,
    applied: AppliedMode,
}

/// The values of the display control that the window uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AppliedMode {
    window_mode: WindowMode,
    /// Only for fullscreen. `None` is the mode of the desktop.
    fullscreen_mode: Option<DisplayMode>,
}

impl From<&DisplayValues> for AppliedMode {
    fn from(values: &DisplayValues) -> Self {
        let window_mode = values.settings.window_mode;
        Self {
            window_mode,
            fullscreen_mode: values
                .fullscreen_mode
                .filter(|_| window_mode == WindowMode::Fullscreen),
        }
    }
}

impl<W: DisplayWindow> WindowModes<W> {
    pub(crate) fn new(window: W, window_mode: WindowMode, display: &mut DisplayControl) -> Self {
        display.use_window_host(desktop_display(window.has_exclusive_fullscreen()));
        Self {
            window,
            applied: AppliedMode {
                window_mode,
                fullscreen_mode: None,
            },
        }
    }

    pub(crate) fn read_monitors(&mut self, _display: &mut DisplayControl) {}

    pub(crate) fn window_moved(&mut self, _display: &mut DisplayControl) {}

    /// Applies only the window mode, as the host does now.
    pub(crate) fn update(&mut self, display: &mut DisplayControl, _now: Instant) {
        let wanted = AppliedMode::from(display.current());
        if wanted.window_mode == self.applied.window_mode {
            return;
        }
        self.applied = wanted;
        self.window.show(match wanted.window_mode {
            WindowMode::Windowed => ShownWindow::Windowed,
            WindowMode::Borderless => ShownWindow::Borderless,
            WindowMode::Fullscreen => self
                .current_mode()
                .map_or(ShownWindow::Borderless, ShownWindow::Exclusive),
        });
    }

    pub(crate) fn follow_window(&mut self, display: &mut DisplayControl, _now: Instant) {
        let window_mode = window_mode_now(self.applied.window_mode, self.window.is_fullscreen());
        if window_mode != self.applied.window_mode {
            self.applied.window_mode = window_mode;
            display.follow_window_mode(window_mode);
        }
    }

    pub(crate) fn next_update(&self, _display: &DisplayControl, _now: Instant) -> Option<Instant> {
        None
    }

    pub(crate) fn leave_exclusive_fullscreen(&mut self) {}

    fn current_mode(&self) -> Option<W::Mode> {
        let id = self.window.monitor_id()?;
        let mut monitors = self.window.monitors().into_iter();
        let monitor = monitors.find(|monitor| monitor.id == id)?;
        current_video_mode(
            self.window.video_modes(&id),
            monitor.size,
            monitor.refresh_rate_millihertz,
        )
    }
}
