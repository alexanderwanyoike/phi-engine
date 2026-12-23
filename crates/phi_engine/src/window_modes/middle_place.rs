use phi_render::WindowSize;
use winit::dpi::{PhysicalPosition, PhysicalSize, Position, Size};

use super::monitor_area::MonitorArea;

/// A window in the middle of a monitor, in the physical pixels of this monitor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MiddlePlace {
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) size: WindowSize,
}

impl MiddlePlace {
    /// A window that is larger than the monitor starts at its corner, so the player can get the
    /// title bar.
    pub(crate) fn on(monitor: MonitorArea, size: WindowSize) -> Self {
        let start = |start: i32, room: u32, size: u32| {
            start.saturating_add_unsigned(room.saturating_sub(size) / 2)
        };
        let position = PhysicalPosition::new(
            start(monitor.position.x, monitor.size.width, size.width),
            start(monitor.position.y, monitor.size.height, size.height),
        );
        Self { position, size }
    }

    pub(crate) fn winit_position(&self) -> Position {
        self.position.into()
    }

    pub(crate) fn winit_size(&self) -> Size {
        winit_size(self.size)
    }
}

pub(crate) fn winit_size(size: WindowSize) -> Size {
    PhysicalSize::new(size.width, size.height).into()
}
