use std::time::Duration;

use crate::display_change::{DisplayChange, RevertReason};
use crate::display_confirm::Confirm;
use crate::display_error::DisplayError;
use crate::display_mode::DisplayMode;
use crate::display_monitor::DisplayMonitor;
use crate::display_patch::DisplayPatch;
use crate::display_settings::DisplaySettings;
use crate::display_values::DisplayValues;
use crate::headless_display::{headless_modes, headless_monitors};

/// The display of the game: the live values, the kept values and the change that waits.
///
/// A change of the window waits for a confirm, and the old values come back if nobody gives
/// one. docs/RENDERING.md (Confirm or revert) gives the rules.
#[derive(Debug, Clone)]
pub struct DisplayControl {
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

impl DisplayControl {
    /// The display of a game that starts with these settings.
    pub fn new(settings: DisplaySettings) -> Self {
        let values = DisplayValues {
            settings,
            ..DisplayValues::default()
        };
        Self {
            monitors: headless_monitors(),
            modes: headless_modes(),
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
        self.check(patch)?;
        let next = self.current.with_window_values(patch);
        if next != self.current {
            self.current = next;
            self.time_left = Some(confirm.wait());
        }
        Ok(())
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
        Ok(())
    }
}
