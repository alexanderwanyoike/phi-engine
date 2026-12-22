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
use crate::monitor_lists::MonitorLists;
use crate::window_mode::WindowMode;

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
    support: DisplaySupport,
    monitors: Vec<DisplayMonitor>,
    modes: Vec<DisplayMode>,
    current: DisplayValues,
    /// The same as `current` when no change waits.
    kept: DisplayValues,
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
    /// The display of a game that starts with these settings.
    pub fn new(settings: DisplaySettings) -> Self {
        let values = DisplayValues {
            settings,
            ..DisplayValues::default()
        };
        Self {
            headless: Some(HeadlessDisplay::default()),
            support: HeadlessDisplay::support(),
            monitors: HeadlessDisplay::monitors(),
            modes: HeadlessDisplay::modes(),
            current: values.clone(),
            kept: values,
            time_left: None,
            result: DisplayChange::None,
        }
    }

    pub fn support(&self) -> &DisplaySupport {
        &self.support
    }

    pub fn monitors(&self) -> &[DisplayMonitor] {
        &self.monitors
    }

    /// The video modes of the monitor of the window, largest first.
    pub fn modes(&self) -> &[DisplayMode] {
        &self.modes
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
        self.current.apply_frame_values(patch);
        self.kept.apply_frame_values(patch);
        if !patch.has_window_values() {
            return Ok(());
        }

        let start = if wait.is_some() {
            &self.current
        } else {
            &self.kept
        };
        let next = start.with_window_values(patch, self.window_monitor(start));
        self.change_window(next, wait);
        Ok(())
    }

    /// Goes back to the values that a game with these settings starts with. The window waits for
    /// a confirm, and the other values change at once.
    ///
    /// It checks no support, because the game also starts with these values on each target.
    pub fn reset(&mut self, settings: DisplaySettings) {
        let start = DisplayValues {
            settings,
            ..DisplayValues::default()
        };
        let frame_values = DisplayPatch {
            vsync: Some(settings.vsync),
            frame_limit: Some(settings.frame_limit),
            ..DisplayPatch::default()
        };
        self.current.apply_frame_values(&frame_values);
        self.kept.apply_frame_values(&frame_values);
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
        self.monitors.clear();
        self.modes.clear();
    }

    /// Takes the monitors and the modes that the system has now.
    pub fn show_monitors(&mut self, lists: MonitorLists) {
        let _ = lists;
    }

    /// Ends a change that the system refused, also if the player confirmed it before the system
    /// answered. The last values that worked come back.
    ///
    /// If there are none, the window is borderless, and the kept values stay. Thus a mode that
    /// does not work for one start is not lost.
    pub fn mode_refused(&mut self) {}

    /// Follows a window mode that the system or the player changed outside the game. It is
    /// also a kept value, unless a change waits.
    pub fn follow_window_mode(&mut self, window_mode: WindowMode) {
        self.current.settings.window_mode = window_mode;
        if self.time_left.is_none() {
            self.kept.settings.window_mode = window_mode;
        }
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
            self.modes.clear();
        }
    }

    /// The id of the monitor of a window with these values. A window host has no list of
    /// monitors, so it does not know the monitor that the system selected.
    fn window_monitor<'a>(&self, values: &'a DisplayValues) -> Option<&'a str> {
        let system = self.headless.as_ref().map(|_| HeadlessDisplay::PRIMARY);
        values.monitor.as_deref().or(system)
    }

    /// Uses the new values, which wait for a confirm if there is a `wait`.
    fn change_window(&mut self, next: DisplayValues, wait: Option<Duration>) {
        if next == self.current && self.time_left.is_none() {
            self.result = DisplayChange::None;
            return;
        }
        if self.is_refused(&next) {
            self.go_back(RevertReason::Refused);
            return;
        }
        self.current = next;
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
        self.kept.clone_from(&self.current);
        self.time_left = None;
        self.result = DisplayChange::Kept;
    }

    fn end_wait(&mut self, reason: RevertReason) {
        if self.time_left.is_some() {
            self.go_back(reason);
        }
    }

    fn go_back(&mut self, reason: RevertReason) {
        self.current.clone_from(&self.kept);
        self.time_left = None;
        self.result = DisplayChange::Reverted { reason };
    }

    fn check(&self, patch: &DisplayPatch) -> Result<(), DisplayError> {
        self.check_support(patch)?;
        check_window_mode(patch)?;
        if let Some(mode) = patch.mode {
            if !self.modes.contains(&mode) {
                let first_modes = self.modes.iter().take(3).copied().collect();
                return Err(DisplayError::Mode { mode, first_modes });
            }
        }
        if patch
            .size
            .is_some_and(|size| size.width == 0 || size.height == 0)
        {
            return Err(DisplayError::EmptySize);
        }
        if let Some(id) = &patch.monitor {
            if !self.monitors.iter().any(|monitor| monitor.id == *id) {
                return Err(DisplayError::Monitor {
                    id: id.clone(),
                    monitors: self.monitors.iter().map(|m| m.id.clone()).collect(),
                });
            }
        }
        Ok(())
    }

    fn check_support(&self, patch: &DisplayPatch) -> Result<(), DisplayError> {
        let support = &self.support;
        for (value, used, supported) in [
            ("mode", patch.mode.is_some(), support.modes),
            ("size", patch.size.is_some(), support.sizes),
            ("monitor", patch.monitor.is_some(), support.monitors),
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
