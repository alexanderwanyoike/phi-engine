use phi_render::{DisplayMode, DisplayMonitor, WindowSize};
use winit::dpi::{PhysicalPosition, PhysicalSize};

use crate::video_mode::display_mode;

/// A monitor and its video mode, as the system gives them now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MonitorNow {
    pub(crate) id: String,
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) refresh_rate_millihertz: Option<u32>,
    pub(crate) primary: bool,
}

impl MonitorNow {
    pub(super) fn mode(&self) -> DisplayMode {
        display_mode(self.size, self.refresh_rate_millihertz.unwrap_or_default())
    }
}

impl From<&MonitorNow> for DisplayMonitor {
    fn from(monitor: &MonitorNow) -> Self {
        Self {
            id: monitor.id.clone(),
            width: monitor.size.width,
            height: monitor.size.height,
            primary: monitor.primary,
        }
    }
}

/// The position of a window in the middle of a monitor. A window that is larger starts at the
/// corner of the monitor, so the player can get its title bar.
pub(crate) fn middle(
    monitor: PhysicalPosition<i32>,
    room: PhysicalSize<u32>,
    window: WindowSize,
) -> PhysicalPosition<i32> {
    let start = |start: i32, room: u32, size: u32| {
        start.saturating_add_unsigned(room.saturating_sub(size) / 2)
    };
    PhysicalPosition::new(
        start(monitor.x, room.width, window.width),
        start(monitor.y, room.height, window.height),
    )
}
