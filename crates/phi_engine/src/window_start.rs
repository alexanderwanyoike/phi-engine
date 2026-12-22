use phi_render::{DisplayValues, WindowMode, WindowSize};
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, WindowAttributes};

use crate::window_modes::{find_monitor, middle, window_size};

/// The window mode of the new window. docs/RENDERING.md (Window mode at start) gives the
/// reason that a fullscreen window opens as borderless.
pub(crate) fn start_window_mode(values: &DisplayValues) -> WindowMode {
    match values.settings.window_mode {
        WindowMode::Windowed => WindowMode::Windowed,
        WindowMode::Borderless | WindowMode::Fullscreen => WindowMode::Borderless,
    }
}

/// The window opens with the size and on the monitor of the player, so that the player does not
/// see a change.
pub(crate) fn start_attributes(
    mut attributes: WindowAttributes,
    values: &DisplayValues,
    default_size: LogicalSize<u32>,
    monitors: impl Iterator<Item = MonitorHandle>,
) -> WindowAttributes {
    let monitor = values.monitor.as_deref();
    let monitor = monitor.and_then(|id| find_monitor(monitors, id));
    if let Some(WindowSize { width, height }) = values.window_size {
        attributes = attributes.with_inner_size(PhysicalSize::new(width, height));
    }
    if start_window_mode(values) == WindowMode::Borderless {
        return attributes.with_fullscreen(Some(Fullscreen::Borderless(monitor)));
    }
    let Some(monitor) = monitor else {
        return attributes;
    };
    let size = values
        .window_size
        .unwrap_or_else(|| window_size(default_size.to_physical(monitor.scale_factor())));
    attributes.with_position(middle(monitor.position(), monitor.size(), size))
}
