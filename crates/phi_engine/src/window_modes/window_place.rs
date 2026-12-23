use phi_render::WindowSize;

use super::display_window::DisplayWindow;
use super::winit_display::window_size;

/// The window size and the monitor that the window really has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WindowPlace {
    /// `None` if the window has a size that is not a window size, for example a maximized window.
    pub(crate) size: Option<WindowSize>,
    /// The id of the monitor, if the system gives it.
    pub(crate) monitor: Option<String>,
}

impl WindowPlace {
    /// `None` for a minimized window.
    pub(super) fn of(window: &impl DisplayWindow) -> Option<Self> {
        let place = window.place()?;
        let monitors = window.monitors();
        let monitor = monitors
            .iter()
            .find(|monitor| Some(&monitor.id) == place.monitor.as_ref());
        // The window manager of X11 can make a window fullscreen, and winit does not see this.
        let monitor_size = monitor.map(|monitor| window_size(monitor.size));
        Some(Self {
            size: place
                .size
                .filter(|size| Some(*size) != monitor_size && size.is_possible()),
            monitor: place.monitor,
        })
    }
}
