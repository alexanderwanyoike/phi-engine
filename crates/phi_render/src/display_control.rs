use std::time::Duration;

use crate::display_change::{DisplayChange, RevertReason};
use crate::display_confirm::Confirm;
use crate::display_error::DisplayError;
use crate::display_mode::DisplayMode;
use crate::display_monitor::DisplayMonitor;
use crate::display_patch::DisplayPatch;
use crate::display_settings::DisplaySettings;
use crate::display_support::DisplaySupport;
use crate::display_values::DisplayValues;
use crate::headless_display::HeadlessDisplay;
use crate::missing_values::MissingValues;
use crate::monitor_lists::MonitorLists;
use crate::page_fullscreen::PageFullscreen;
use crate::window_mode::WindowMode;
use crate::window_size::WindowSize;

mod page;

/// The display of the game: what the host supports, the live values and the kept values.
///
/// A change of the window waits for a confirm, and the old values come back if nobody gives
/// one. docs/RENDERING.md (Confirm or revert) gives the rules.
///
/// The control is headless until a window host takes it.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayControl {
    /// `None` when a window host has the display.
    headless: Option<HeadlessDisplay>,
    /// `None` when no page has the display.
    page: Option<PageFullscreen>,
    support: DisplaySupport,
    lists: MonitorLists,
    /// The values that the game asked for last. They are the kept values when no change waits.
    wanted: DisplayValues,
    /// The wanted values, or the values that the display uses in place of them. For example, a
    /// system with no exclusive fullscreen uses borderless for `fullscreen`.
    current: DisplayValues,
    kept: DisplayValues,
    missing: MissingValues,
    /// The saved video mode can end the game, so a revert does not go back to it.
    blocks_fullscreen: bool,
    /// The values from before the last change that was kept, for a system that refuses it later.
    older: Option<DisplayValues>,
    /// The time until the kept values come back, while a change waits.
    time_left: Option<Duration>,
    /// The result of the last change that ended.
    result: DisplayChange,
}

impl Default for DisplayControl {
    fn default() -> Self {
        Self::new(DisplaySettings::default())
    }
}

impl DisplayControl {
    /// The display of a game that starts with these values.
    pub fn new(values: impl Into<DisplayValues>) -> Self {
        let values = values.into();
        let mut control = Self {
            headless: Some(HeadlessDisplay::default()),
            page: None,
            support: HeadlessDisplay::support(),
            lists: HeadlessDisplay::lists(),
            missing: MissingValues::of(&values, &HeadlessDisplay::lists()),
            wanted: values.clone(),
            current: values.clone(),
            kept: values,
            blocks_fullscreen: false,
            older: None,
            time_left: None,
            result: DisplayChange::None,
        };
        control.current = control.usable(&control.wanted);
        control
    }

    pub fn support(&self) -> &DisplaySupport {
        &self.support
    }

    pub fn monitors(&self) -> &[DisplayMonitor] {
        &self.lists.monitors
    }

    /// The video modes of the monitor of the window, largest first.
    pub fn modes(&self) -> &[DisplayMode] {
        &self.lists.modes
    }

    /// The id of the item of `monitors` that has the window. `None` when the system gives no
    /// monitor of the window, or one that is not in the list, such as a monitor that went away.
    pub fn window_monitor(&self) -> Option<&str> {
        let id = self.lists.window_monitor.as_deref()?;
        self.monitors()
            .iter()
            .any(|monitor| monitor.id == id)
            .then_some(id)
    }

    /// The values that the display uses now.
    pub fn current(&self) -> &DisplayValues {
        &self.current
    }

    /// The values that the player kept. They come back when nobody confirms a change.
    pub fn kept(&self) -> &DisplayValues {
        &self.kept
    }

    pub fn change(&self) -> DisplayChange {
        self.time_left.map_or(self.result, |left| {
            let seconds_left = left.as_secs_f32();
            DisplayChange::Waiting { seconds_left }
        })
    }

    /// Changes the values of the patch. An error changes no value.
    ///
    /// A window change that needs no confirm ends a wait and starts from the kept values, so
    /// that it cannot keep a value that nobody confirmed.
    pub fn apply(&mut self, patch: &DisplayPatch, confirm: Confirm) -> Result<(), DisplayError> {
        let wait = confirm.wait()?;
        self.check(patch)?;
        self.missing.found(patch);
        self.apply_frame_values(patch);
        if !patch.has_window_values() {
            return Ok(());
        }

        let start = if wait.is_some() {
            &self.wanted
        } else {
            &self.kept
        };
        let monitor = start.monitor.as_deref().or(self.window_monitor());
        let mut next = start.with_window_values(patch, monitor);
        if next.settings.window_mode == WindowMode::Fullscreen {
            next.fullscreen_mode = next
                .fullscreen_mode
                .filter(|mode| self.modes().contains(mode));
        }
        self.change_window(next, wait);
        Ok(())
    }

    /// Goes back to the values that a game with these settings starts with. The window waits for
    /// a confirm, and the other values change at once.
    ///
    /// It checks no support, because the game also starts with these values on each target.
    pub fn reset(&mut self, settings: DisplaySettings) {
        let start = DisplayValues::from(settings);
        self.apply_frame_values(&DisplayPatch {
            vsync: Some(settings.vsync),
            frame_limit: Some(settings.frame_limit),
            ..DisplayPatch::default()
        });
        if start == self.kept && self.time_left.is_some() {
            self.revert();
        } else {
            let wait = Duration::from_secs_f32(Confirm::DEFAULT_SECONDS);
            self.change_window(start, Some(wait));
        }
    }

    /// Keeps the change that waits.
    pub fn confirm(&mut self) {
        if self.time_left.is_some() {
            self.keep();
        }
    }

    /// Puts the kept values back, if a change waits.
    pub fn revert(&mut self) {
        self.end_wait(RevertReason::Player);
    }

    /// Puts the kept values back, if a change waits when the window closes.
    pub fn window_lost(&mut self) {
        self.end_wait(RevertReason::WindowLost);
    }

    /// Advances the timer of a change that waits. A window host gives the real time, so that
    /// a pause or a slow frame does not make the wait longer.
    pub fn advance(&mut self, time: Duration) {
        let Some(left) = self.time_left else {
            return;
        };
        let left = left.saturating_sub(time);
        if left.is_zero() {
            self.go_back(RevertReason::Timeout);
        } else {
            self.time_left = Some(left);
        }
    }

    /// Advances the timer by the time of a step in a game with no window.
    pub(crate) fn advance_headless(&mut self, step: Duration) {
        if self.headless.is_some() {
            self.advance(step);
        }
    }

    /// Gives the display to a window host, which tells what its target supports.
    pub fn use_window_host(&mut self, support: DisplaySupport) {
        self.headless = None;
        self.support = support;
        self.lists = MonitorLists::default();
        self.missing = MissingValues::default();
        self.current = self.usable(&self.wanted);
    }

    /// Takes the monitors and the modes that the system has now. A monitor that went away stays
    /// a kept value, but the display does not use it until the player selects it again.
    pub fn show_monitors(&mut self, lists: MonitorLists) {
        self.missing.add_monitor(&self.current, &lists);
        self.missing.remove_from(&mut self.current);
        self.support.modes = !lists.modes.is_empty();
        self.lists = lists;
    }

    /// Ends a change that the system refused, also if the player confirmed it before the system
    /// answered. The last values that worked come back.
    ///
    /// If there are none, the window is borderless, and the kept values stay. Thus a mode that
    /// does not work for one start is not lost. A page stays in the window of the browser.
    pub fn mode_refused(&mut self) {
        let is_page = self.stop_page_request();
        if self.time_left.is_none() {
            let Some(older) = self.older.take() else {
                if !is_page {
                    self.current.settings.window_mode = WindowMode::Borderless;
                }
                self.result = DisplayChange::Reverted {
                    reason: RevertReason::Refused,
                };
                return;
            };
            self.kept = older;
        }
        self.go_back(RevertReason::Refused);
    }

    /// Follows a window mode that the system or the player changed outside the game. It is
    /// also a kept value, unless a change waits.
    pub fn follow_window_mode(&mut self, window_mode: WindowMode) {
        self.follow(|values| values.settings.window_mode = window_mode);
    }

    /// Takes the monitors and the modes that the system has at the start of the window. A saved
    /// monitor or mode that is not there stays a kept value, but the display does not use it.
    pub fn show_start_monitors(&mut self, lists: MonitorLists) {
        self.missing = MissingValues::of(&self.wanted, &lists);
        self.missing.log();
        self.show_monitors(lists);
        self.current = self.usable(&self.wanted);
    }

    /// Follows a size that the player or the system gave the window. It is also a kept value,
    /// unless a change waits.
    pub fn follow_window_size(&mut self, size: WindowSize) {
        self.follow(|values| values.window_size = Some(size));
    }

    /// Follows a move of the window to a different monitor. It is also a kept value, unless a
    /// change waits.
    pub fn follow_monitor(&mut self, id: &str) {
        self.missing.found_monitor(id);
        self.follow(|values| values.monitor = Some(id.to_owned()));
    }

    /// Uses borderless fullscreen in place of a saved video mode that can end the game. The kept
    /// values stay, and a revert goes back to borderless.
    pub fn block_saved_fullscreen(&mut self) {
        self.blocks_fullscreen = true;
        self.current = self.usable_kept();
    }

    /// Ends the block of `block_saved_fullscreen`. The host calls it when the player kept an
    /// exclusive mode and the monitor has this mode.
    pub fn allow_saved_fullscreen(&mut self) {
        self.blocks_fullscreen = false;
    }

    /// Makes the headless display refuse a mode, as a driver can. It changes nothing for a
    /// window host.
    pub fn refuse_mode(&mut self, mode: DisplayMode) {
        if let Some(headless) = &mut self.headless {
            headless.refuse(mode);
        }
    }

    /// Makes the headless display a target with no exclusive fullscreen, such as Wayland. It
    /// changes nothing for a window host.
    pub fn remove_fullscreen(&mut self) {
        if self.headless.is_some() {
            self.support
                .window_modes
                .retain(|mode| *mode != WindowMode::Fullscreen);
            self.support.modes = false;
            self.lists.modes.clear();
            self.current = self.usable(&self.wanted);
        }
    }

    fn follow(&mut self, change: impl Fn(&mut DisplayValues)) {
        change(&mut self.wanted);
        change(&mut self.current);
        if self.time_left.is_none() {
            change(&mut self.kept);
        }
    }

    /// Changes the values that need no confirm.
    fn apply_frame_values(&mut self, patch: &DisplayPatch) {
        let values = [&mut self.wanted, &mut self.current, &mut self.kept];
        for values in values.into_iter().chain(&mut self.older) {
            values.apply_frame_values(patch);
        }
    }

    /// The values that the display uses for the wanted ones.
    fn usable(&self, wanted: &DisplayValues) -> DisplayValues {
        let mut values = wanted.clone();
        let window_mode = &mut values.settings.window_mode;
        if *window_mode == WindowMode::Fullscreen
            && !self.support.window_modes.contains(window_mode)
        {
            *window_mode = WindowMode::Borderless;
        }
        if let Some(page_mode) = self.page_window_mode() {
            *window_mode = page_mode;
        }
        self.missing.remove_from(&mut values);
        values
    }

    /// The values that the display uses for the kept ones.
    fn usable_kept(&self) -> DisplayValues {
        let mut values = self.usable(&self.kept);
        let window_mode = &mut values.settings.window_mode;
        if self.blocks_fullscreen && *window_mode == WindowMode::Fullscreen {
            *window_mode = WindowMode::Borderless;
        }
        values
    }

    /// Uses the new values, which wait for a confirm if there is a `wait`. If the player sees no
    /// change, there is nothing to confirm.
    fn change_window(&mut self, next: DisplayValues, wait: Option<Duration>) {
        let current = self.usable(&next);
        if current == self.current && self.time_left.is_none() && self.page_has(&next) {
            self.kept.clone_from(&next);
            self.wanted = next;
            self.result = DisplayChange::None;
            return;
        }
        self.start_page_wait(wait);
        self.older = None;
        if self.is_refused(&next) {
            self.go_back(RevertReason::Refused);
            return;
        }
        self.wanted = next;
        self.current = current;
        self.time_left = wait;
        if wait.is_none() {
            self.keep();
        }
    }

    fn is_refused(&self, values: &DisplayValues) -> bool {
        values.settings.window_mode == WindowMode::Fullscreen
            && values
                .fullscreen_mode
                .zip(self.headless.as_ref())
                .is_some_and(|(mode, headless)| headless.refuses(mode))
    }

    fn keep(&mut self) {
        self.older = Some(std::mem::replace(&mut self.kept, self.wanted.clone()));
        self.time_left = None;
        self.result = DisplayChange::Kept;
    }

    fn end_wait(&mut self, reason: RevertReason) {
        if self.time_left.is_some() {
            self.go_back(reason);
        }
    }

    fn go_back(&mut self, reason: RevertReason) {
        self.wanted.clone_from(&self.kept);
        self.current = self.usable_kept();
        self.time_left = None;
        self.result = DisplayChange::Reverted { reason };
    }

    fn check(&self, patch: &DisplayPatch) -> Result<(), DisplayError> {
        self.check_support(patch)?;
        check_window_mode(patch)?;
        if let Some(mode) = patch.mode {
            if !self.modes().contains(&mode) {
                let first_modes = self.modes().iter().take(3).copied().collect();
                return Err(DisplayError::Mode { mode, first_modes });
            }
        }
        if patch.size.is_some_and(|size| !size.is_possible()) {
            return Err(DisplayError::Size);
        }
        if let Some(id) = &patch.monitor {
            if !self.monitors().iter().any(|monitor| monitor.id == *id) {
                return Err(DisplayError::Monitor {
                    id: id.clone(),
                    monitors: self.monitors().iter().map(|m| m.id.clone()).collect(),
                });
            }
        }
        Ok(())
    }

    fn check_support(&self, patch: &DisplayPatch) -> Result<(), DisplayError> {
        let support = &self.support;
        let moves_window = patch
            .monitor
            .as_deref()
            .is_some_and(|id| Some(id) != self.window_monitor());
        for (value, used, supported) in [
            ("mode", patch.mode.is_some(), support.modes),
            ("size", patch.size.is_some(), support.sizes),
            ("monitor", moves_window, support.monitors),
            ("vsync", patch.vsync.is_some(), support.vsync),
            (
                "frame_limit",
                patch.frame_limit.is_some(),
                support.frame_limit,
            ),
        ] {
            if used && !supported {
                return Err(DisplayError::Unsupported(value));
            }
        }
        match patch.window_mode {
            Some(window_mode) if !support.window_modes.contains(&window_mode) => {
                Err(DisplayError::WindowMode {
                    window_mode,
                    supported: support.window_modes.clone(),
                })
            }
            _ => Ok(()),
        }
    }
}

/// A mode is only for fullscreen, and a size is only for a window.
fn check_window_mode(patch: &DisplayPatch) -> Result<(), DisplayError> {
    let (value, needs) = match (patch.mode, patch.size) {
        (Some(_), Some(_)) => return Err(DisplayError::ModeAndSize),
        (Some(_), None) => ("mode", WindowMode::Fullscreen),
        (None, Some(_)) => ("size", WindowMode::Windowed),
        (None, None) => return Ok(()),
    };
    match patch.window_mode {
        Some(window_mode) if window_mode != needs => Err(DisplayError::OtherWindowMode {
            value,
            needs,
            window_mode,
        }),
        _ => Ok(()),
    }
}
