use winit::dpi::PhysicalSize;

use super::monitor_now::MonitorNow;

/// The area of all monitors together, from the origin of the X screen. The X server gives an
/// error for a mode outside its screen, and winit panics then. winit does not give the size of
/// the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ScreenArea {
    right: i64,
    bottom: i64,
}

impl ScreenArea {
    pub(crate) fn of(monitors: &[MonitorNow]) -> Self {
        let end = |position: i32, size: u32| i64::from(position) + i64::from(size);
        monitors.iter().fold(Self::default(), |area, monitor| Self {
            right: area.right.max(end(monitor.position.x, monitor.size.width)),
            bottom: area
                .bottom
                .max(end(monitor.position.y, monitor.size.height)),
        })
    }

    /// Whether the monitor can have this size at its position.
    pub(crate) fn has_room(&self, monitor: &MonitorNow, size: PhysicalSize<u32>) -> bool {
        i64::from(monitor.position.x) + i64::from(size.width) <= self.right
            && i64::from(monitor.position.y) + i64::from(size.height) <= self.bottom
    }
}

#[cfg(test)]
mod tests {
    use winit::dpi::{PhysicalPosition, PhysicalSize};

    use super::super::monitor_now::MonitorNow;
    use super::ScreenArea;

    fn monitor(x: i32, y: i32, width: u32, height: u32) -> MonitorNow {
        MonitorNow {
            id: format!("at {x}, {y}"),
            position: PhysicalPosition::new(x, y),
            size: PhysicalSize::new(width, height),
            scale: 1.0,
            refresh_rate_millihertz: Some(60_000),
            primary: false,
        }
    }

    #[test]
    fn a_mode_that_is_larger_than_the_screen_has_no_room() {
        let laptop = monitor(0, 0, 1920, 1080);
        let area = ScreenArea::of(std::slice::from_ref(&laptop));

        assert!(area.has_room(&laptop, PhysicalSize::new(1920, 1080)));
        assert!(area.has_room(&laptop, PhysicalSize::new(1280, 720)));
        assert!(!area.has_room(&laptop, PhysicalSize::new(2560, 1080)));
        assert!(!area.has_room(&laptop, PhysicalSize::new(1920, 1440)));
    }

    #[test]
    fn the_room_of_a_monitor_starts_at_its_position() {
        let left = monitor(0, 0, 1920, 1080);
        let right = monitor(1920, 0, 2560, 1440);
        let area = ScreenArea::of(&[left.clone(), right.clone()]);

        // The larger mode covers a part of the other monitor, and the X server permits it.
        assert!(area.has_room(&left, PhysicalSize::new(3840, 1440)));
        assert!(area.has_room(&right, PhysicalSize::new(2560, 1440)));
        assert!(!area.has_room(&right, PhysicalSize::new(2880, 1440)));
    }
}
