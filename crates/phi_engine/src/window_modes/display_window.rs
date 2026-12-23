use phi_render::WindowSize;
use winit::dpi::LogicalSize;

use super::middle_place::MiddlePlace;
use super::monitor_now::MonitorNow;
use super::shown_window::ShownWindow;
use super::window_place::WindowPlace;
use crate::video_mode::VideoMode;

/// What the window host needs from the window system to change the video mode. A test uses a
/// double, so that it changes no real monitor.
pub(crate) trait DisplayWindow {
    type Mode: VideoMode;

    /// Whether the system has exclusive fullscreen.
    fn has_exclusive_fullscreen(&self) -> bool;

    /// Whether a mode must have room in the area of all monitors. A larger mode stops winit on
    /// X11.
    fn has_screen_limit(&self) -> bool;

    fn monitors(&self) -> Vec<MonitorNow>;

    /// The id of the monitor that the window is on.
    fn monitor_id(&self) -> Option<String>;

    fn video_modes(&self, monitor_id: &str) -> Vec<Self::Mode>;

    /// Asks the system if it can use the mode, where the system can answer. It changes nothing.
    fn accepts(&self, monitor_id: &str, mode: &Self::Mode) -> bool;

    /// Shows the window on this monitor. `None` is the monitor that the window is on. A monitor
    /// has no effect for a window that is not fullscreen.
    fn show(&self, window: ShownWindow<Self::Mode>, monitor_id: Option<&str>);

    /// The place that the window has now. `None` for a minimized window.
    fn place(&self) -> Option<WindowPlace>;

    /// The size of `[window]` in `phi.toml`.
    fn default_size(&self) -> LogicalSize<u32>;

    /// The display scale of the window.
    fn scale(&self) -> f64;

    fn set_size(&self, size: WindowSize);

    /// Moves a window that is not fullscreen, and gives it the size.
    fn move_to(&self, place: MiddlePlace);

    fn is_fullscreen(&self) -> bool;
}
