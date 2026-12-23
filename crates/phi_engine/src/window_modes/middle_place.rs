use phi_render::WindowSize;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize, Position, Size};

use super::monitor_area::MonitorArea;

/// A window in the middle of a monitor, in the physical pixels of this monitor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MiddlePlace {
    pub(crate) position: PhysicalPosition<i32>,
    pub(crate) size: WindowSize,
    scale: f64,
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
        Self {
            position,
            size,
            scale: monitor.scale,
        }
    }

    /// The position and the size for winit.
    pub(crate) fn for_winit(&self) -> (Position, Size) {
        if cfg!(target_os = "macos") {
            self.in_points()
        } else {
            (self.position.into(), winit_size(self.size))
        }
    }

    /// All screens of macOS have one system of coordinates in points. winit 0.30 changes a
    /// physical value to points with the scale of the main screen or of the old screen of the
    /// window, and that is wrong for a monitor with another scale.
    fn in_points(self) -> (Position, Size) {
        let position: LogicalPosition<f64> = self.position.to_logical(self.scale);
        let size = PhysicalSize::new(self.size.width, self.size.height);
        let size: LogicalSize<f64> = size.to_logical(self.scale);
        (position.into(), size.into())
    }
}

pub(crate) fn winit_size(size: WindowSize) -> Size {
    PhysicalSize::new(size.width, size.height).into()
}

#[cfg(test)]
mod tests {
    use phi_render::WindowSize;
    use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};

    use super::MiddlePlace;
    use crate::window_modes::MonitorArea;

    const SIZE: WindowSize = WindowSize {
        width: 1600,
        height: 900,
    };

    fn monitor(x: i32, width: u32, height: u32, scale: f64) -> MonitorArea {
        MonitorArea {
            position: PhysicalPosition::new(x, 0),
            size: PhysicalSize::new(width, height),
            scale,
        }
    }

    #[test]
    fn a_window_is_in_the_middle_or_at_the_corner_of_a_small_monitor() {
        let large = MiddlePlace::on(monitor(1512, 1920, 1080, 1.0), SIZE);
        let small = MiddlePlace::on(monitor(1512, 1280, 720, 1.0), SIZE);

        assert_eq!(large.position, PhysicalPosition::new(1512 + 160, 90));
        assert_eq!(small.position, PhysicalPosition::new(1512, 0));
    }

    /// Both monitors start at the same point of macOS, 1512 points from the left.
    #[test]
    fn the_points_use_the_scale_of_the_monitor_of_the_window() {
        let single = MiddlePlace::on(monitor(1512, 1920, 1080, 1.0), SIZE);
        let double = MiddlePlace::on(monitor(3024, 3840, 2160, 2.0), SIZE);

        let points = LogicalPosition::new(1672.0, 90.0);
        let size = LogicalSize::new(1600.0, 900.0);
        assert_eq!(single.in_points(), (points.into(), size.into()));
        let points = LogicalPosition::new(1512.0 + 560.0, 315.0);
        let size = LogicalSize::new(800.0, 450.0);
        assert_eq!(double.in_points(), (points.into(), size.into()));
    }
}
