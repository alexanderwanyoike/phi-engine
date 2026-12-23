use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;
use std::time::Duration;

use phi_render::WindowSize;
use web_time::Instant;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};

use crate::video_mode::test_mode::{mode, Mode};
use crate::video_mode::VideoMode;
use crate::window_modes::display_window::DisplayWindow;
use crate::window_modes::middle_place::MiddlePlace;
use crate::window_modes::monitor_now::MonitorNow;
use crate::window_modes::shown_window::ShownWindow;
use crate::window_modes::window_place::WindowPlace;

pub(super) const UHD: Mode = mode(3840, 2160, 60_000, 32);
pub(super) const QHD: Mode = mode(2560, 1440, 144_000, 32);
pub(super) const HD: Mode = mode(1280, 720, 60_000, 32);
pub(super) const VGA: Mode = mode(640, 480, 60_000, 32);

/// The size of `phi.toml` at the scale 1.
pub(super) const DEFAULT_SIZE: WindowSize = WindowSize {
    width: 1280,
    height: 800,
};

/// A window system with two monitors, side by side. The window is on the first one.
#[derive(Clone)]
pub(super) struct FakeDisplay(Rc<RefCell<System>>);

pub(super) struct System {
    pub(super) monitors: Vec<MonitorNow>,
    pub(super) window_monitor: usize,
    pub(super) modes: Vec<Mode>,
    pub(super) shown: Vec<ShownWindow<Mode>>,
    pub(super) has_fullscreen: bool,
    pub(super) has_screen_limit: bool,
    /// The driver keeps its mode and gives no error.
    pub(super) ignores_changes: bool,
    /// The system answers that it cannot use this mode.
    pub(super) unusable: Option<Mode>,
    /// The monitor whose mode comes back after exclusive fullscreen, and this mode. As winit on
    /// X11, the system keeps it only when the window enters exclusive fullscreen.
    desktop: Option<(usize, Mode)>,
    /// The size while the window is not fullscreen.
    pub(super) window_size: WindowSize,
    /// The window came to a monitor with this scale, and the event did not come.
    pub(super) new_scale: Option<f64>,
    /// The last position that the host gave the window.
    pub(super) position: Option<PhysicalPosition<i32>>,
    pub(super) is_minimized: bool,
    pub(super) is_maximized: bool,
    /// The monitor where the system puts a window that leaves fullscreen.
    pub(super) leaves_fullscreen_to: Option<usize>,
    pub(super) now: Instant,
    /// The time that the system needs to show a window.
    pub(super) show_time: Duration,
    /// The next change of the window panics, as winit does when the system refuses it.
    pub(super) panics_once: bool,
}

impl FakeDisplay {
    /// A desktop at 2560 x 1440.
    pub(super) fn new() -> Self {
        Self(Rc::new(RefCell::new(System {
            monitors: vec![monitor("DP-1", 0, QHD), monitor("DP-2", 2560, HD)],
            window_monitor: 0,
            modes: vec![HD, mode(5120, 1440, 60_000, 32), QHD, UHD],
            shown: Vec::new(),
            has_fullscreen: true,
            has_screen_limit: true,
            ignores_changes: false,
            unusable: None,
            desktop: None,
            window_size: DEFAULT_SIZE,
            new_scale: None,
            position: None,
            is_minimized: false,
            is_maximized: false,
            leaves_fullscreen_to: None,
            now: Instant::now(),
            show_time: Duration::ZERO,
            panics_once: false,
        })))
    }

    pub(super) fn system(&self) -> RefMut<'_, System> {
        self.0.borrow_mut()
    }

    /// The mode of the monitor of the window.
    pub(super) fn size(&self) -> PhysicalSize<u32> {
        let system = self.read();
        system.monitors[system.window_monitor].size
    }

    /// The size of each monitor.
    pub(super) fn sizes(&self) -> Vec<PhysicalSize<u32>> {
        let monitors = &self.read().monitors;
        monitors.iter().map(|monitor| monitor.size).collect()
    }

    pub(super) fn last_shown(&self) -> Option<ShownWindow<Mode>> {
        self.read().shown.last().copied()
    }

    fn read(&self) -> Ref<'_, System> {
        self.0.borrow()
    }
}

impl System {
    fn scale(&self) -> f64 {
        self.monitors[self.window_monitor].scale
    }

    pub(super) fn use_mode(&mut self, mode: Mode) {
        self.set_mode(self.window_monitor, mode);
    }

    fn set_mode(&mut self, monitor: usize, mode: Mode) {
        let monitor = &mut self.monitors[monitor];
        monitor.size = mode.size();
        monitor.refresh_rate_millihertz = Some(mode.refresh_rate_millihertz());
    }

    fn mode(&self, monitor: usize) -> Mode {
        let monitor = &self.monitors[monitor];
        let PhysicalSize { width, height } = monitor.size;
        let refresh_rate = monitor.refresh_rate_millihertz.unwrap_or_default();
        mode(width, height, refresh_rate, 32)
    }
}

fn monitor(id: &str, x: i32, mode: Mode) -> MonitorNow {
    MonitorNow {
        id: id.to_owned(),
        position: PhysicalPosition::new(x, 0),
        size: mode.size(),
        scale: 1.0,
        refresh_rate_millihertz: Some(mode.refresh_rate_millihertz()),
        primary: x == 0,
    }
}

impl DisplayWindow for FakeDisplay {
    type Mode = Mode;

    fn has_exclusive_fullscreen(&self) -> bool {
        self.read().has_fullscreen
    }

    fn has_screen_limit(&self) -> bool {
        self.read().has_screen_limit
    }

    fn monitors(&self) -> Vec<MonitorNow> {
        self.read().monitors.clone()
    }

    fn monitor_id(&self) -> Option<String> {
        let system = self.read();
        Some(system.monitors[system.window_monitor].id.clone())
    }

    fn video_modes(&self, _monitor_id: &str) -> Vec<Mode> {
        self.read().modes.clone()
    }

    fn accepts(&self, _monitor_id: &str, mode: &Mode) -> bool {
        self.read().unusable != Some(*mode)
    }

    fn show(&self, window: ShownWindow<Mode>, monitor_id: Option<&str>) {
        let mut system = self.system();
        if window == ShownWindow::Windowed {
            system.window_monitor = system.leaves_fullscreen_to.unwrap_or(system.window_monitor);
        }
        if let Some(id) = monitor_id.filter(|_| window != ShownWindow::Windowed) {
            let position = system.monitors.iter().position(|monitor| monitor.id == id);
            system.window_monitor = position.expect("the monitor is there");
        }
        let was_exclusive = matches!(system.shown.last(), Some(ShownWindow::Exclusive(_)));
        system.shown.push(window);
        assert!(!std::mem::take(&mut system.panics_once), "refused");
        let show_time = system.show_time;
        system.now += show_time;
        let monitor = system.window_monitor;
        let change = match window {
            ShownWindow::Exclusive(mode) => {
                if !was_exclusive {
                    system.desktop = Some((monitor, system.mode(monitor)));
                }
                Some((monitor, mode))
            }
            ShownWindow::Windowed | ShownWindow::Borderless => system.desktop.take(),
        };
        if let Some((monitor, mode)) = change.filter(|_| !system.ignores_changes) {
            system.set_mode(monitor, mode);
        }
    }

    fn place(&self) -> Option<WindowPlace> {
        let system = self.read();
        let monitor = &system.monitors[system.window_monitor];
        let fullscreen = WindowSize {
            width: monitor.size.width,
            height: monitor.size.height,
        };
        (!system.is_minimized).then_some(WindowPlace {
            size: (!system.is_maximized).then_some(if self.is_fullscreen() {
                fullscreen
            } else {
                system.window_size
            }),
            monitor: Some(monitor.id.clone()),
        })
    }

    fn default_size(&self) -> LogicalSize<u32> {
        LogicalSize::new(DEFAULT_SIZE.width, DEFAULT_SIZE.height)
    }

    fn scale(&self) -> f64 {
        self.read().scale()
    }

    fn set_size(&self, size: WindowSize) {
        self.system().window_size = size;
    }

    fn move_to(&self, place: MiddlePlace) {
        let mut system = self.system();
        system.window_size = place.size;
        let old_scale = system.scale();
        let position = place.position;
        let is_on = |monitor: &MonitorNow| position.x >= monitor.position.x;
        system.window_monitor = system.monitors.iter().rposition(is_on).unwrap_or(0);
        system.position = Some(position);
        system.new_scale = Some(system.scale()).filter(|scale| *scale != old_scale);
    }

    fn is_fullscreen(&self) -> bool {
        !matches!(self.last_shown(), None | Some(ShownWindow::Windowed))
    }
}
