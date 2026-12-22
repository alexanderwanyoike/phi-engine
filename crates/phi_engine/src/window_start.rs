use phi_render::{DisplayControl, WindowMode, WindowSize};
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, WindowAttributes};

use crate::window_modes::{find_monitor, middle, window_size};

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
        mut attributes: WindowAttributes,
        default_size: LogicalSize<u32>,
        monitors: impl Iterator<Item = MonitorHandle>,
    ) -> WindowAttributes {
        let monitor = self.monitor.as_deref();
        let monitor = monitor.and_then(|id| find_monitor(monitors, id));
        if let Some(WindowSize { width, height }) = self.size {
            attributes = attributes.with_inner_size(PhysicalSize::new(width, height));
        }
        if self.window_mode == WindowMode::Borderless {
            return attributes.with_fullscreen(Some(Fullscreen::Borderless(monitor)));
        }
        let Some(monitor) = monitor else {
            return attributes;
        };
        let size = self
            .size
            .unwrap_or_else(|| window_size(default_size.to_physical(monitor.scale_factor())));
        attributes.with_position(middle(monitor.position(), monitor.size(), size))
    }
}

#[cfg(test)]
mod tests {
    use phi_render::{DisplayControl, DisplayValues};

    use super::WindowStart;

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
}
