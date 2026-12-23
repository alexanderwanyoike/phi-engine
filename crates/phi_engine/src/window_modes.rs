//! The window mode and the video mode of a desktop window.

use std::time::Duration;

mod display_window;
mod mode_check;
mod mode_list;
mod monitor_now;
mod screen_area;
mod shown_window;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod windows_mode_test;
mod winit_display;
#[cfg(target_os = "linux")]
mod x11_library;
#[cfg(target_os = "linux")]
mod x11_monitor_events;
#[cfg(target_os = "linux")]
mod x11_true_rates;

use phi_render::{
    DisplayChange, DisplayControl, DisplayMode, DisplayMonitor, DisplayValues, MonitorLists,
    WindowMode,
};
use web_time::Instant;
use winit::dpi::PhysicalSize;

use display_window::DisplayWindow;
use mode_check::{CheckReason, ModeCheck};
use mode_list::{find_mode, mode_list};
use monitor_now::MonitorNow;
use screen_area::ScreenArea;
use shown_window::ShownWindow;
pub(crate) use winit_display::WinitDisplay;

use crate::desktop_display::desktop_display;
use crate::video_mode::{current_video_mode, display_mode, VideoMode};
use crate::window_mode_now::window_mode_now;

/// Puts the window in the window mode and the video mode of the display control. It gives the
/// desktop its video mode back at the end, also when the game panics.
pub(crate) struct WindowModes<W: DisplayWindow> {
    window: W,
    applied: AppliedMode,
    exclusive: bool,
    /// The monitor of exclusive fullscreen with the mode of the desktop. It stays until the
    /// desktop has this mode again.
    desktop: Option<MonitorNow>,
    /// Measured only while the desktop has its own mode. The X screen keeps its size when a
    /// monitor goes to a small mode, but the area of the monitors becomes smaller. A new
    /// measurement would remove the large modes, and then nobody could go back to them.
    area: ScreenArea,
    check: Option<ModeCheck>,
}

/// The values of the display control that the window uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AppliedMode {
    window_mode: WindowMode,
    /// Only for fullscreen. `None` is the mode of the desktop.
    fullscreen_mode: Option<DisplayMode>,
}

impl From<&DisplayValues> for AppliedMode {
    fn from(values: &DisplayValues) -> Self {
        let window_mode = values.settings.window_mode;
        Self {
            window_mode,
            fullscreen_mode: values
                .fullscreen_mode
                .filter(|_| window_mode == WindowMode::Fullscreen),
        }
    }
}

impl<W: DisplayWindow> WindowModes<W> {
    /// Takes a window that opened in this window mode, and gives the display control what the
    /// system supports.
    pub(crate) fn new(window: W, window_mode: WindowMode, display: &mut DisplayControl) -> Self {
        let mut modes = Self {
            window,
            applied: AppliedMode {
                window_mode,
                fullscreen_mode: None,
            },
            exclusive: false,
            desktop: None,
            area: ScreenArea::default(),
            check: None,
        };
        display.use_window_host(desktop_display(modes.window.has_exclusive_fullscreen()));
        modes.read_monitors(display);
        modes
    }

    /// Gives the display control the monitors and the modes that the system has now.
    pub(crate) fn read_monitors(&mut self, display: &mut DisplayControl) {
        if !self.window.has_exclusive_fullscreen() {
            return;
        }
        let monitors = self.window.monitors();
        if self.desktop.is_none() {
            self.area = ScreenArea::of(&monitors);
        }
        let window_monitor = self.window.monitor_id();
        let modes = monitors
            .iter()
            .find(|monitor| Some(&monitor.id) == window_monitor.as_ref())
            .map(|monitor| self.selectable_modes(monitor))
            .unwrap_or_default();
        display.show_monitors(MonitorLists {
            monitors: monitors.iter().map(DisplayMonitor::from).collect(),
            window_monitor,
            modes,
        });
    }

    /// Reads the monitors again if the window is on another monitor.
    pub(crate) fn window_moved(&mut self, display: &mut DisplayControl) {
        if self.window.monitor_id().as_deref() != display.window_monitor() {
            self.read_monitors(display);
        }
    }

    /// Applies a change of the display control, and checks the last change of the video mode.
    pub(crate) fn update(&mut self, display: &mut DisplayControl, clock: impl Fn() -> Instant) {
        self.check_mode(display, clock());
        loop {
            let wanted = AppliedMode::from(display.current());
            if wanted == self.applied {
                break;
            }
            self.read_monitors(display);
            if self.apply(wanted, &clock) {
                self.applied = wanted;
            } else {
                display.mode_refused();
            }
        }
    }

    /// Puts a change of the fullscreen state that the system or the player made in the display
    /// control. Then RPC gives the real window mode, and a later change back works.
    pub(crate) fn follow_window(&mut self, display: &mut DisplayControl, now: Instant) {
        let window_mode = window_mode_now(self.applied.window_mode, self.window.is_fullscreen());
        if window_mode != self.applied.window_mode {
            self.applied = AppliedMode {
                window_mode,
                fullscreen_mode: None,
            };
            self.leave(now);
            display.follow_window_mode(window_mode);
        }
    }

    /// The time of the next `update()` that a window with no frames needs.
    pub(crate) fn next_update(&self, display: &DisplayControl, now: Instant) -> Option<Instant> {
        let timer = match display.change() {
            DisplayChange::Waiting { seconds_left } => {
                Some(now + Duration::from_secs_f32(seconds_left))
            }
            _ => None,
        };
        let check = self.check.as_ref().map(|check| check.end);
        [timer, check].into_iter().flatten().min()
    }

    /// Gives the desktop its video mode back. X11 does not do this when a program ends.
    pub(crate) fn leave_exclusive_fullscreen(&mut self) {
        if std::mem::take(&mut self.exclusive) {
            self.window.show(ShownWindow::Borderless);
        }
    }

    /// The modes for the player. The list is empty when the monitor uses a mode that is not in its
    /// own list, for example a rotated monitor of X11.
    fn selectable_modes(&self, monitor: &MonitorNow) -> Vec<DisplayMode> {
        let modes = self.window.video_modes(&monitor.id);
        let list = mode_list(&modes, |size| self.has_room(monitor, size));
        if list.contains(&monitor.mode()) {
            list
        } else {
            Vec::new()
        }
    }

    fn has_room(&self, monitor: &MonitorNow, size: PhysicalSize<u32>) -> bool {
        !self.window.has_screen_limit() || self.area.has_room(monitor, size)
    }

    /// Changes the window. Gives `false` and changes nothing if the monitor cannot use the mode.
    fn apply(&mut self, wanted: AppliedMode, clock: &impl Fn() -> Instant) -> bool {
        let shown = match wanted.window_mode {
            WindowMode::Windowed => ShownWindow::Windowed,
            WindowMode::Borderless => ShownWindow::Borderless,
            WindowMode::Fullscreen => match self.video_mode(wanted.fullscreen_mode) {
                Some((monitor, mode)) => {
                    self.enter(monitor, mode, clock);
                    return true;
                }
                None if wanted.fullscreen_mode.is_some() => return false,
                None => {
                    tracing::info!("The display has no video mode for exclusive fullscreen, so the window uses borderless fullscreen");
                    ShownWindow::Borderless
                }
            },
        };
        // winit can panic here, and `drop` must not ask it again then.
        self.exclusive = false;
        self.window.show(shown);
        self.leave(clock());
        true
    }

    /// The monitor of the window, and its video mode for exclusive fullscreen.
    fn video_mode(&self, wanted: Option<DisplayMode>) -> Option<(MonitorNow, W::Mode)> {
        if !self.window.has_exclusive_fullscreen() {
            return None;
        }
        let id = self.window.monitor_id()?;
        let mut monitors = self.window.monitors().into_iter();
        let monitor = monitors.find(|monitor| monitor.id == id)?;
        let modes = self.window.video_modes(&id);
        let mode = if let Some(wanted) = wanted {
            let has_room = |mode: &W::Mode| self.has_room(&monitor, mode.size());
            find_mode(modes.into_iter().filter(has_room), wanted)
        } else {
            let desktop = self.desktop.as_ref().filter(|desktop| desktop.id == id);
            let desktop = desktop.unwrap_or(&monitor);
            current_video_mode(modes, desktop.size, desktop.refresh_rate_millihertz)
        }?;
        self.window.accepts(&id, &mode).then_some((monitor, mode))
    }

    fn enter(&mut self, monitor: MonitorNow, mode: W::Mode, clock: &impl Fn() -> Instant) {
        let monitor_id = monitor.id.clone();
        let wanted = display_mode(mode.size(), mode.refresh_rate_millihertz());
        if self
            .desktop
            .as_ref()
            .is_some_and(|desktop| desktop.id != monitor.id)
        {
            // winit on X11 keeps the desktop mode of one monitor, and only when the window goes
            // from borderless or windowed to exclusive fullscreen.
            self.leave_exclusive_fullscreen();
            self.desktop = None;
        }
        self.desktop.get_or_insert(monitor);
        self.exclusive = true;
        self.window.show(ShownWindow::Exclusive(mode));
        self.check = Some(ModeCheck {
            monitor_id,
            mode: wanted,
            // A change can take longer than the check, and its events come after it.
            end: clock() + ModeCheck::TIME,
            reason: CheckReason::Enter,
        });
    }

    fn leave(&mut self, now: Instant) {
        self.exclusive = false;
        self.check = self.desktop.as_ref().map(|desktop| ModeCheck {
            monitor_id: desktop.id.clone(),
            mode: desktop.mode(),
            end: now + ModeCheck::TIME,
            reason: CheckReason::Leave,
        });
    }

    /// Compares the real mode with the mode that the monitor must have. winit gives no error for
    /// a mode that the driver ignored.
    fn check_mode(&mut self, display: &mut DisplayControl, now: Instant) {
        let Some(check) = &self.check else {
            return;
        };
        let monitors = self.window.monitors();
        let real = monitors
            .iter()
            .find(|monitor| monitor.id == check.monitor_id);
        let real = real.map(MonitorNow::mode);
        let is_correct = real == Some(check.mode);
        if !is_correct && now < check.end {
            return;
        }
        if !is_correct {
            tracing::warn!(wanted = %check.mode, ?real, "The monitor did not change to the video mode");
        }
        match check.reason {
            CheckReason::Enter if !is_correct => display.mode_refused(),
            CheckReason::Enter => {}
            CheckReason::Leave => self.desktop = None,
        }
        self.check = None;
        self.read_monitors(display);
    }
}

impl<W: DisplayWindow> Drop for WindowModes<W> {
    fn drop(&mut self) {
        self.leave_exclusive_fullscreen();
    }
}
