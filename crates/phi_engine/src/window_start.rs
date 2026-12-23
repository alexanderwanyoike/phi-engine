use phi_render::{DisplayControl, WindowMode, WindowSize};
use winit::dpi::LogicalSize;
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, WindowAttributes};

use crate::window_modes::{find_monitor, window_size, winit_size, MiddlePlace, MonitorArea};

/// How the window opens. It opens with the size and on the monitor of the player, so that the
/// player does not see a change.
#[derive(Debug)]
pub(crate) struct WindowStart {
    /// docs/RENDERING.md (Window mode at start) gives the reason that a fullscreen window opens
    /// as borderless.
    pub(crate) window_mode: WindowMode,
    size: Option<WindowSize>,
    monitor: Option<String>,
}

impl WindowStart {
    pub(crate) fn of(display: &DisplayControl) -> Self {
        // Before the window opens, the current values have no monitor that the headless display
        // does not have.
        let values = display.kept();
        Self {
            window_mode: match values.settings.window_mode {
                WindowMode::Windowed => WindowMode::Windowed,
                WindowMode::Borderless | WindowMode::Fullscreen => WindowMode::Borderless,
            },
            size: values.window_size,
            monitor: values.monitor.clone(),
        }
    }

    pub(crate) fn attributes(
        &self,
        attributes: WindowAttributes,
        default_size: LogicalSize<u32>,
        monitors: impl Iterator<Item = MonitorHandle>,
    ) -> WindowAttributes {
        let monitor = self.monitor.as_deref();
        let monitor = monitor.and_then(|id| find_monitor(monitors, id));
        if self.window_mode == WindowMode::Windowed {
            return self.in_window(attributes, default_size, monitor.as_ref().map(Into::into));
        }
        self.with_size(attributes)
            .with_fullscreen(Some(Fullscreen::Borderless(monitor)))
    }

    /// The attributes of a normal window. With no monitor, the system selects its place.
    fn in_window(
        &self,
        attributes: WindowAttributes,
        default_size: LogicalSize<u32>,
        monitor: Option<MonitorArea>,
    ) -> WindowAttributes {
        let Some(monitor) = monitor else {
            return self.with_size(attributes);
        };
        let size = self
            .size
            .unwrap_or_else(|| window_size(default_size.to_physical(monitor.scale)));
        let (position, size) = MiddlePlace::on(monitor, size).for_winit();
        attributes.with_position(position).with_inner_size(size)
    }

    fn with_size(&self, attributes: WindowAttributes) -> WindowAttributes {
        match self.size {
            Some(size) => attributes.with_inner_size(winit_size(size)),
            None => attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_render::{DisplayControl, DisplayValues, WindowSize};
    use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
    use winit::window::WindowAttributes;

    use super::WindowStart;
    use crate::window_modes::{MiddlePlace, MonitorArea};

    #[test]
    fn the_window_opens_on_the_saved_monitor_before_the_display_control_has_the_real_list() {
        let monitor = Some("DP-2".to_owned());
        let display = DisplayControl::new(DisplayValues {
            monitor: monitor.clone(),
            ..DisplayValues::default()
        });

        let start = WindowStart::of(&display);

        assert_eq!(start.monitor, monitor);
    }

    #[test]
    fn the_attributes_have_the_size_of_the_player_in_the_middle_of_the_saved_monitor() {
        let monitor = MonitorArea {
            position: PhysicalPosition::new(2560, 0),
            size: PhysicalSize::new(3840, 2160),
            scale: 1.5,
        };
        let small = size(640, 360);
        // The size of `phi.toml` gets the scale of the monitor.
        for (saved, expected) in [(Some(small), small), (None, size(1920, 1200))] {
            let start = WindowStart::of(&DisplayControl::new(DisplayValues {
                window_size: saved,
                ..DisplayValues::default()
            }));

            let attributes = start.in_window(
                WindowAttributes::default(),
                LogicalSize::new(1280, 800),
                Some(monitor),
            );

            let (position, size) = MiddlePlace::on(monitor, expected).for_winit();
            assert_eq!(attributes.position, Some(position));
            assert_eq!(attributes.inner_size, Some(size));
        }
    }

    fn size(width: u32, height: u32) -> WindowSize {
        WindowSize { width, height }
    }
}
