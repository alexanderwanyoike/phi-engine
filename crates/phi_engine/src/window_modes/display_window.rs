use super::monitor_now::MonitorNow;
use super::shown_window::ShownWindow;
use crate::video_mode::VideoMode;

/// What the window host needs from the window system to change the video mode. A test uses a
/// double, so that it changes no real monitor.
pub(crate) trait DisplayWindow {
    type Mode: VideoMode;

    /// Whether the system has exclusive fullscreen.
    fn has_exclusive_fullscreen(&self) -> bool;

    /// Whether a mode must have room in the area of all monitors. A larger mode ends the game on
    /// X11.
    fn has_screen_limit(&self) -> bool;

    fn monitors(&self) -> Vec<MonitorNow>;

    /// The id of the monitor that the window is on.
    fn monitor_id(&self) -> Option<String>;

    fn video_modes(&self, monitor_id: &str) -> Vec<Self::Mode>;

    /// Asks the system if it can use the mode, where the system can answer. It changes nothing.
    fn accepts(&self, monitor_id: &str, mode: &Self::Mode) -> bool;

    fn show(&self, window: ShownWindow<Self::Mode>);

    fn is_fullscreen(&self) -> bool;
}
