use crate::display_mode::DisplayMode;
use crate::display_monitor::DisplayMonitor;

/// The monitors of the player, as a window host reads them from the system.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MonitorLists {
    pub monitors: Vec<DisplayMonitor>,
    /// The id of the monitor that the window is on, if the system gives it.
    pub window_monitor: Option<String>,
    /// The video modes of that monitor, largest first. The list is empty when the player cannot
    /// select a mode.
    pub modes: Vec<DisplayMode>,
}
