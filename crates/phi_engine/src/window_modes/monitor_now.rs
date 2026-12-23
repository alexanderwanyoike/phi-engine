use phi_render::{DisplayMode, DisplayMonitor};
use winit::dpi::{PhysicalPosition, PhysicalSize};

use super::monitor_area::MonitorArea;
use crate::video_mode::display_mode;

/// A monitor and its video mode, as the system gives them now.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MonitorNow {
    pub(crate) id: String,
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) scale: f64,
    pub(crate) refresh_rate_millihertz: Option<u32>,
    pub(crate) primary: bool,
}

impl MonitorNow {
    pub(super) fn area(&self) -> MonitorArea {
        MonitorArea {
            position: self.position,
            size: self.size,
            scale: self.scale,
        }
    }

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
