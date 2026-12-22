use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

use winit::dpi::{PhysicalPosition, PhysicalSize};

use crate::video_mode::test_mode::{mode, Mode};
use crate::video_mode::VideoMode;
use crate::window_modes::display_window::DisplayWindow;
use crate::window_modes::monitor_now::MonitorNow;
use crate::window_modes::shown_window::ShownWindow;

pub(super) const UHD: Mode = mode(3840, 2160, 60_000, 32);
pub(super) const QHD: Mode = mode(2560, 1440, 144_000, 32);
pub(super) const HD: Mode = mode(1280, 720, 60_000, 32);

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
    desktop: Mode,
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
            desktop: QHD,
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

    pub(super) fn last_shown(&self) -> Option<ShownWindow<Mode>> {
        self.read().shown.last().copied()
    }

    fn read(&self) -> Ref<'_, System> {
        self.0.borrow()
    }
}

impl System {
    pub(super) fn use_mode(&mut self, mode: Mode) {
        let monitor = &mut self.monitors[self.window_monitor];
        monitor.size = mode.size();
        monitor.refresh_rate_millihertz = Some(mode.refresh_rate_millihertz());
    }
}

fn monitor(id: &str, x: i32, mode: Mode) -> MonitorNow {
    MonitorNow {
        id: id.to_owned(),
        position: PhysicalPosition::new(x, 0),
        size: mode.size(),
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

    fn show(&self, window: ShownWindow<Mode>) {
        let mut system = self.system();
        system.shown.push(window);
        let mode = match window {
            ShownWindow::Exclusive(mode) => mode,
            ShownWindow::Windowed | ShownWindow::Borderless => system.desktop,
        };
        if !system.ignores_changes {
            system.use_mode(mode);
        }
    }

    fn is_fullscreen(&self) -> bool {
        !matches!(self.last_shown(), None | Some(ShownWindow::Windowed))
    }
}
