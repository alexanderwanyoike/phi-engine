use winit::dpi::{PhysicalPosition, PhysicalSize};

/// A monitor and its video mode, as the system gives them now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MonitorNow {
    pub(crate) id: String,
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) refresh_rate_millihertz: Option<u32>,
    pub(crate) primary: bool,
}
