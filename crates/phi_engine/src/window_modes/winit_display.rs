use std::sync::Arc;

use phi_render::WindowSize;
use winit::dpi::{LogicalSize, PhysicalSize, Size};
use winit::monitor::{MonitorHandle, VideoModeHandle};
#[cfg(target_os = "macos")]
use winit::platform::macos::MonitorHandleExtMacOS;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Fullscreen, Window};

use super::display_window::DisplayWindow;
use super::middle_place::{winit_size, MiddlePlace};
use super::monitor_now::MonitorNow;
use super::shown_window::ShownWindow;
use super::window_place::WindowPlace;
#[cfg(windows)]
use super::windows_mode_test::windows_accepts;
#[cfg(target_os = "linux")]
use super::x11_monitor_events::receive_monitor_events;
#[cfg(target_os = "linux")]
use super::x11_true_rates::X11TrueRates;

/// The window and the monitors of the real system.
pub(crate) struct WinitDisplay {
    window: Arc<Window>,
    default_size: LogicalSize<u32>,
    /// winit stops the game for a mode that is gone, so the host must know the modes of now.
    sees_monitor_changes: bool,
}

impl WinitDisplay {
    pub(crate) fn new(window: Arc<Window>, default_size: LogicalSize<u32>) -> Self {
        #[cfg(target_os = "linux")]
        let sees_monitor_changes = receive_monitor_events(&window);
        #[cfg(not(target_os = "linux"))]
        let sees_monitor_changes = true;
        Self {
            window,
            default_size,
            sees_monitor_changes,
        }
    }

    fn monitor(&self, monitor_id: &str) -> Option<MonitorHandle> {
        find_monitor(self.window.available_monitors(), monitor_id)
    }

    fn request_size(&self, size: Size) {
        // The answer is only the size of now, and an event gives each new size.
        let _ = self.window.request_inner_size(size);
    }

    fn raw_handle(&self) -> Option<RawWindowHandle> {
        self.window
            .window_handle()
            .ok()
            .map(|handle| handle.as_raw())
    }
}

impl DisplayWindow for WinitDisplay {
    type Mode = VideoModeHandle;

    fn has_exclusive_fullscreen(&self) -> bool {
        // winit ignores exclusive fullscreen on Wayland.
        let is_wayland = matches!(self.raw_handle(), Some(RawWindowHandle::Wayland(_)));
        self.sees_monitor_changes && !is_wayland
    }

    fn has_screen_limit(&self) -> bool {
        matches!(
            self.raw_handle(),
            Some(RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_))
        )
    }

    fn monitors(&self) -> Vec<MonitorNow> {
        let primary = self.window.primary_monitor();
        self.window
            .available_monitors()
            .filter_map(|monitor| {
                Some(MonitorNow {
                    id: id(&monitor)?,
                    position: monitor.position(),
                    size: monitor.size(),
                    scale: monitor.scale_factor(),
                    refresh_rate_millihertz: monitor.refresh_rate_millihertz(),
                    primary: Some(&monitor) == primary.as_ref(),
                })
            })
            .collect()
    }

    fn monitor_id(&self) -> Option<String> {
        // On X11 this can be an old copy, so only its id is safe to use.
        self.window.current_monitor().as_ref().and_then(id)
    }

    fn video_modes(&self, monitor_id: &str) -> Vec<VideoModeHandle> {
        let monitor = self.monitor(monitor_id);
        let modes = monitor
            .into_iter()
            .flat_map(|monitor| monitor.video_modes());
        #[cfg(target_os = "linux")]
        if let Some(rates) = X11TrueRates::read(&self.window) {
            return modes.filter(|mode| rates.has(mode)).collect();
        }
        modes.collect()
    }

    #[cfg(windows)]
    fn accepts(&self, monitor_id: &str, mode: &VideoModeHandle) -> bool {
        windows_accepts(monitor_id, mode)
    }

    #[cfg(not(windows))]
    fn accepts(&self, _monitor_id: &str, _mode: &VideoModeHandle) -> bool {
        true
    }

    fn show(&self, window: ShownWindow<VideoModeHandle>, monitor_id: Option<&str>) {
        self.window.set_fullscreen(match window {
            ShownWindow::Windowed => None,
            ShownWindow::Borderless => {
                let monitor = monitor_id.and_then(|id| self.monitor(id));
                Some(Fullscreen::Borderless(monitor))
            }
            // The handle of a mode also has its monitor.
            ShownWindow::Exclusive(mode) => Some(Fullscreen::Exclusive(mode)),
        });
    }

    fn place(&self) -> Option<WindowPlace> {
        let PhysicalSize { width, height } = self.window.inner_size();
        // Windows gives a minimized window no size and a place outside all monitors.
        if width == 0 || height == 0 || self.window.is_minimized() == Some(true) {
            return None;
        }
        Some(WindowPlace {
            size: (!self.window.is_maximized()).then_some(WindowSize { width, height }),
            monitor: self.monitor_id(),
        })
    }

    fn default_size(&self) -> LogicalSize<u32> {
        self.default_size
    }

    fn scale(&self) -> f64 {
        self.window.scale_factor()
    }

    fn set_size(&self, size: WindowSize) {
        self.request_size(winit_size(size));
    }

    fn move_to(&self, place: MiddlePlace) {
        let (position, size) = place.for_winit();
        self.request_size(size);
        self.window.set_outer_position(position);
    }

    fn is_fullscreen(&self) -> bool {
        self.window.fullscreen().is_some()
    }
}

pub(crate) fn find_monitor(
    mut monitors: impl Iterator<Item = MonitorHandle>,
    monitor_id: &str,
) -> Option<MonitorHandle> {
    monitors.find(|monitor| id(monitor).as_deref() == Some(monitor_id))
}

pub(crate) fn window_size(size: PhysicalSize<u32>) -> WindowSize {
    WindowSize {
        width: size.width,
        height: size.height,
    }
}

/// On macOS, the name is the model, so two equal monitors have one name.
#[cfg(target_os = "macos")]
fn id(monitor: &MonitorHandle) -> Option<String> {
    Some(monitor.native_id().to_string())
}

#[cfg(not(target_os = "macos"))]
fn id(monitor: &MonitorHandle) -> Option<String> {
    monitor.name()
}
