//! The window mode and the video mode of a desktop window.

use std::time::Duration;

mod applied_window;
mod display_window;
mod fullscreen_start;
mod middle_place;
mod mode_check;
mod mode_list;
mod monitor_area;
mod monitor_now;
mod screen_area;
mod shown_window;
mod start_guard;
#[cfg(test)]
mod tests;
mod window_place;
mod window_watch;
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
    DisplayChange, DisplayControl, DisplayMode, DisplayMonitor, MonitorLists, WindowMode,
    WindowSize,
};
use web_time::Instant;
use winit::dpi::PhysicalSize;

use applied_window::AppliedWindow;
use display_window::DisplayWindow;
use fullscreen_start::FullscreenStart;
pub(crate) use middle_place::{winit_size, MiddlePlace};
use mode_check::{CheckReason, ModeCheck};
use mode_list::{find_mode, mode_list};
pub(crate) use monitor_area::MonitorArea;
use monitor_now::MonitorNow;
use screen_area::ScreenArea;
use shown_window::ShownWindow;
pub(crate) use start_guard::StartGuard;
use window_place::WindowPlace;
use window_watch::WindowWatch;
pub(crate) use winit_display::{find_monitor, window_size, WinitDisplay};

use crate::desktop_display::desktop_display;
use crate::video_mode::{current_video_mode, display_mode, VideoMode};
use crate::window_mode_now::window_mode_now;

/// Gives the window the mode, the size and the monitor of the display control, and gives the
/// control the size and the monitor that the player selects with the window itself. It gives the
/// desktop its video mode back at the end, also when the game panics.
pub(crate) struct WindowModes<W: DisplayWindow> {
    window: W,
    applied: AppliedWindow,
    exclusive: bool,
    /// The monitor of exclusive fullscreen with the mode of the desktop. It stays until the
    /// desktop has this mode again.
    desktop: Option<MonitorNow>,
    /// Measured only while the desktop has its own mode. The X screen keeps its size when a
    /// monitor goes to a small mode, but the area of the monitors becomes smaller. A new
    /// measurement would remove the large modes, and then nobody could go back to them.
    area: ScreenArea,
    check: Option<ModeCheck>,
    watch: WindowWatch,
    guard: StartGuard,
    /// The host did not go to a saved video mode yet.
    needs_guard: bool,
    /// The monitor that the system selected, for the time after a monitor of the player.
    system_monitor: Option<String>,
    /// The monitor of the last time that the window was not fullscreen. The system puts it there
    /// when it leaves fullscreen.
    windowed_monitor: Option<String>,
}

impl<W: DisplayWindow> WindowModes<W> {
    /// Takes a window that opened in this window mode, and gives the display control what the
    /// system supports.
    pub(crate) fn new(
        window: W,
        window_mode: WindowMode,
        guard: StartGuard,
        display: &mut DisplayControl,
    ) -> Self {
        let mut modes = Self {
            window,
            applied: AppliedWindow {
                window_mode,
                fullscreen_mode: None,
                window_size: None,
                monitor: None,
            },
            exclusive: false,
            desktop: None,
            area: ScreenArea::default(),
            check: None,
            watch: WindowWatch::default(),
            guard,
            needs_guard: true,
            system_monitor: None,
            windowed_monitor: None,
        };
        display.use_window_host(desktop_display(modes.window.has_exclusive_fullscreen()));
        if let Some(lists) = modes.lists(display.current().monitor.as_deref()) {
            display.show_start_monitors(lists);
        }
        // The scripts run before the first update, so they must see the block now.
        let values = display.current();
        let is_fullscreen = values.settings.window_mode == WindowMode::Fullscreen;
        let saved = values.fullscreen_mode.filter(|_| is_fullscreen);
        if saved.is_some_and(|mode| modes.guard.blocks(mode)) {
            display.block_saved_fullscreen();
        }
        modes.applied = AppliedWindow {
            window_mode,
            fullscreen_mode: None,
            ..AppliedWindow::from(display.current())
        };
        modes.watch = WindowWatch::new(WindowPlace::of(&modes.window));
        modes
    }

    /// winit can end the game when the system refuses a mode, so the first change to a mode of an
    /// earlier run needs the guard. A mode that the player selects now is not a saved mode yet.
    fn guard_allows(&mut self, wanted: &AppliedWindow, change: DisplayChange) -> bool {
        let is_selected = matches!(change, DisplayChange::Waiting { .. } | DisplayChange::Kept);
        if !self.needs_guard || is_selected || wanted.window_mode != WindowMode::Fullscreen {
            return true;
        }
        let target = self.target(wanted.monitor.as_ref());
        let Some((monitor, mode)) = target.zip(wanted.fullscreen_mode) else {
            return true;
        };
        self.needs_guard = false;
        let monitor = monitor.id;
        self.guard.allows(&FullscreenStart { monitor, mode })
    }

    /// Gives the display control the monitors and the modes that the system has now.
    pub(crate) fn read_monitors(&mut self, display: &mut DisplayControl) {
        if let Some(lists) = self.lists(None) {
            let is_there = |id: &String| lists.monitors.iter().any(|monitor| monitor.id == *id);
            self.applied.monitor = self.applied.monitor.take().filter(is_there);
            display.show_monitors(lists);
        }
    }

    /// The monitors, and the modes of the wanted monitor if it is there. If not, it gives the
    /// modes of the monitor of the window.
    fn lists(&mut self, wanted: Option<&str>) -> Option<MonitorLists> {
        if !self.window.has_exclusive_fullscreen() {
            return None;
        }
        let monitors = self.window.monitors();
        if self.desktop.is_none() {
            self.area = ScreenArea::of(&monitors);
        }
        let window_monitor = self.window.monitor_id();
        let find = |id: Option<&str>| monitors.iter().find(|monitor| Some(&*monitor.id) == id);
        let modes = find(wanted)
            .or_else(|| find(window_monitor.as_deref()))
            .map(|monitor| self.selectable_modes(monitor))
            .unwrap_or_default();
        Some(MonitorLists {
            monitors: monitors.iter().map(DisplayMonitor::from).collect(),
            window_monitor,
            modes,
        })
    }

    /// The window has a new size or a new position. Reads the monitors again if it is on another
    /// monitor.
    pub(crate) fn window_changed(&mut self, display: &mut DisplayControl) {
        self.watch.window_changed();
        if self.window.monitor_id().as_deref() != display.window_monitor() {
            self.read_monitors(display);
        }
    }

    /// The size for a window that comes to a monitor with another scale because of a change of
    /// the host. winit keeps only the logical size. `None` if the player moved the window.
    pub(crate) fn size_at_new_scale(&self, scale: f64, now: Instant) -> Option<WindowSize> {
        let is_window = self.applied.window_mode == WindowMode::Windowed;
        (is_window && !self.watch.is_settled(now))
            .then(|| self.size_at(self.applied.window_size, scale))
    }

    /// Applies a change of the display control, checks the last change of the video mode, and
    /// follows the player.
    pub(crate) fn update(&mut self, display: &mut DisplayControl, clock: impl Fn() -> Instant) {
        self.check_mode(display, clock());
        while AppliedWindow::from(display.current()) != self.applied {
            // The wanted monitor can be gone.
            self.read_monitors(display);
            let wanted = AppliedWindow::from(display.current());
            if !self.guard_allows(&wanted, display.change()) {
                display.block_saved_fullscreen();
                continue;
            }
            if self.apply(&wanted, &clock) {
                self.applied = wanted;
                self.watch.host_changed();
            } else {
                display.mode_refused();
            }
        }
        self.follow_player(display, clock());
        self.update_guard(display);
    }

    fn update_guard(&mut self, display: &mut DisplayControl) {
        if self.check.is_some() {
            return;
        }
        self.guard.start_ended();
        if self.exclusive && display.change() == DisplayChange::Kept {
            self.needs_guard = false;
            self.guard.player_kept_mode();
            display.allow_saved_fullscreen();
        }
    }

    /// Puts a size or a monitor that the player gave the window in the display control.
    fn follow_player(&mut self, display: &mut DisplayControl, now: Instant) {
        let Some((old, place)) = self.watch.player_change(&self.window, now) else {
            return;
        };
        let monitors = self.window.monitors();
        let is_there = |id: &String| monitors.iter().any(|monitor| monitor.id == *id);
        if old.monitor.as_ref().is_some_and(|id| !is_there(id)) {
            // The system moved the window, and it can still change its size.
            self.watch.host_changed();
            return;
        }
        let new_size = place.size.filter(|_| place.size != old.size);
        if let Some(size) = new_size.filter(|_| self.applied.window_mode == WindowMode::Windowed) {
            self.applied.window_size = Some(size);
            display.follow_window_size(size);
        }
        if place.monitor != old.monitor && display.support().monitors {
            if let Some(id) = place.monitor {
                display.follow_monitor(&id);
                self.applied.monitor = Some(id);
            }
        }
    }

    /// Puts a change of the fullscreen state that the system or the player made in the display
    /// control. Then RPC gives the real window mode, and a later change back works.
    pub(crate) fn follow_window(&mut self, display: &mut DisplayControl, now: Instant) {
        let window_mode = window_mode_now(self.applied.window_mode, self.window.is_fullscreen());
        if window_mode != self.applied.window_mode {
            // With no window size, the next update gives the window the size of the player.
            self.applied = AppliedWindow {
                window_mode,
                fullscreen_mode: None,
                window_size: None,
                monitor: self.applied.monitor.take(),
            };
            self.watch.host_changed();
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

    /// Ends the use of the window in a normal way.
    pub(crate) fn close(&mut self) {
        self.guard.end();
        self.leave_exclusive_fullscreen();
    }

    /// Gives the desktop its video mode back. X11 does not do this when a program ends.
    fn leave_exclusive_fullscreen(&mut self) {
        if std::mem::take(&mut self.exclusive) {
            self.window.show(ShownWindow::Borderless, None);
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
    fn apply(&mut self, wanted: &AppliedWindow, clock: &impl Fn() -> Instant) -> bool {
        let window_monitor = self.window.monitor_id();
        if self.applied.monitor.is_none() {
            self.system_monitor.clone_from(&window_monitor);
        }
        if self.applied.window_mode == WindowMode::Windowed {
            self.windowed_monitor.clone_from(&window_monitor);
        }
        let target = self.target(wanted.monitor.as_ref());
        let target_id = target.as_ref().map(|monitor| monitor.id.clone());
        let shown = match wanted.window_mode {
            WindowMode::Windowed => ShownWindow::Windowed,
            WindowMode::Borderless => ShownWindow::Borderless,
            WindowMode::Fullscreen => match self.video_mode(target.clone(), wanted.fullscreen_mode)
            {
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
        self.window.show(shown, target_id.as_deref());
        self.leave(clock());
        if wanted.window_mode == WindowMode::Windowed {
            self.place_window(wanted.window_size, target);
        }
        true
    }

    /// The monitor for the window, if the host knows the monitors. It is the wanted one if it is
    /// there, or else the one that the system selected, or else the one that the window is on.
    fn target(&self, wanted: Option<&String>) -> Option<MonitorNow> {
        if !self.window.has_exclusive_fullscreen() {
            return None;
        }
        let monitors = self.window.monitors();
        let window_monitor = self.window.monitor_id();
        let find = |id: Option<&String>| {
            let mut monitors = monitors.iter();
            monitors.find(|monitor| Some(&monitor.id) == id).cloned()
        };
        find(wanted)
            .or_else(|| find(self.system_monitor.as_ref()))
            .or_else(|| find(window_monitor.as_ref()))
    }

    /// Gives a window its size, and moves it if the system does not put it on the monitor.
    fn place_window(&self, size: Option<WindowSize>, target: Option<MonitorNow>) {
        let size_at = |scale| self.size_at(size, scale);
        match target.filter(|target| Some(&target.id) != self.windowed_monitor.as_ref()) {
            Some(monitor) => {
                let size = size_at(monitor.scale);
                self.window.move_to(MiddlePlace::on(monitor.area(), size));
            }
            None => self.window.set_size(size_at(self.window.scale())),
        }
    }

    /// The size of `phi.toml` is logical, so it needs the scale.
    fn size_at(&self, size: Option<WindowSize>, scale: f64) -> WindowSize {
        size.unwrap_or_else(|| window_size(self.window.default_size().to_physical(scale)))
    }

    /// The monitor, and its video mode for exclusive fullscreen.
    fn video_mode(
        &self,
        monitor: Option<MonitorNow>,
        wanted: Option<DisplayMode>,
    ) -> Option<(MonitorNow, W::Mode)> {
        let monitor = monitor?;
        let id = &monitor.id;
        let modes = self.window.video_modes(id);
        let mode = if let Some(wanted) = wanted {
            let has_room = |mode: &W::Mode| self.has_room(&monitor, mode.size());
            find_mode(modes.into_iter().filter(has_room), wanted)
        } else {
            let desktop = self.desktop.as_ref().filter(|desktop| desktop.id == *id);
            let desktop = desktop.unwrap_or(&monitor);
            current_video_mode(modes, desktop.size, desktop.refresh_rate_millihertz)
        }?;
        self.window.accepts(id, &mode).then_some((monitor, mode))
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
        self.window
            .show(ShownWindow::Exclusive(mode), Some(&monitor_id));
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
