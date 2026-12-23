use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::monitor::MonitorHandle;

/// The area of a monitor in physical pixels, and its display scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MonitorArea {
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) scale: f64,
}

impl From<&MonitorHandle> for MonitorArea {
    fn from(monitor: &MonitorHandle) -> Self {
        Self {
            position: monitor.position(),
            size: monitor.size(),
            scale: monitor.scale_factor(),
        }
    }
}
