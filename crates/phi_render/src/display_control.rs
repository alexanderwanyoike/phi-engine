use std::time::Duration;

use crate::display_change::{DisplayChange, RevertReason};
use crate::display_confirm::Confirm;
use crate::display_error::DisplayError;
use crate::display_mode::DisplayMode;
use crate::display_monitor::DisplayMonitor;
use crate::display_patch::DisplayPatch;
use crate::display_settings::DisplaySettings;
use crate::display_values::DisplayValues;
use crate::headless_display::HeadlessDisplay;
use crate::window_mode::WindowMode;

/// The display of the game: the live values, the kept values and the change that waits.
///
/// A change of the window waits for a confirm, and the old values come back if nobody gives
/// one. docs/RENDERING.md (Confirm or revert) gives the rules.
#[derive(Debug, Clone)]
pub struct DisplayControl {
    headless: HeadlessDisplay,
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
            headless: HeadlessDisplay::default(),
            monitors: HeadlessDisplay::monitors(),
            modes: HeadlessDisplay::modes(),
            current: values.clone(),
            kept: values,
            time_left: None,
            result: DisplayChange::None,
        }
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

    /// The values that the player kept. The settings file gets these.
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
    pub fn apply(&mut self, patch: &DisplayPatch, confirm: Confirm) -> Result<(), DisplayError> {
        let wait = confirm.wait();
        self.check(patch)?;
        self.current.apply_frame_values(patch);
        self.kept.apply_frame_values(patch);

        let next = self.current.with_window_values(patch);
        let applies_again = self.time_left.is_some() && patch.has_window_values();
        if next == self.current && !applies_again {
            return Ok(());
        }
        if self.is_refused(&next) {
            self.go_back(RevertReason::Refused);
            return Ok(());
        }
        self.current = next;
        self.time_left = wait;
        if wait.is_none() {
            self.keep();
        }
        Ok(())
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

    /// Advances the timer of a change that waits.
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

    /// Makes the headless display refuse a mode, as a driver can.
    pub fn refuse_mode(&mut self, mode: DisplayMode) {
        self.headless.refuse(mode);
    }

    fn is_refused(&self, values: &DisplayValues) -> bool {
        values.settings.window_mode == WindowMode::Fullscreen
            && values
                .fullscreen_mode
                .is_some_and(|mode| self.headless.refuses(mode))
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
        if let Some(mode) = patch.mode {
            if !self.modes.contains(&mode) {
                let first_modes = self.modes.iter().take(3).copied().collect();
                return Err(DisplayError::Mode { mode, first_modes });
            }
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
}
