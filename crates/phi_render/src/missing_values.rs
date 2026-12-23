use crate::display_mode::DisplayMode;
use crate::display_patch::DisplayPatch;
use crate::display_values::DisplayValues;
use crate::monitor_lists::MonitorLists;

/// The saved values that the display of the player did not have at the start, and the monitors
/// that went away after it. They stay kept values, so that they work again at a start where the
/// monitor is there.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct MissingValues {
    mode: Option<DisplayMode>,
    monitors: Vec<String>,
}

impl MissingValues {
    pub(crate) fn of(values: &DisplayValues, lists: &MonitorLists) -> Self {
        let mode = values.fullscreen_mode;
        let mut missing = Self {
            mode: mode.filter(|mode| !lists.modes.contains(mode)),
            monitors: Vec::new(),
        };
        missing.add_monitor(values, lists);
        missing
    }

    /// Adds the monitor of these values if it is not in the lists.
    pub(crate) fn add_monitor(&mut self, values: &DisplayValues, lists: &MonitorLists) {
        let is_there = |id: &String| lists.monitors.iter().any(|monitor| monitor.id == *id);
        self.monitors
            .extend(values.monitor.iter().filter(|id| !is_there(id)).cloned());
    }

    pub(crate) fn log(&self) {
        for monitor in &self.monitors {
            tracing::warn!(
                monitor,
                "The display cannot use the saved monitor now, so the system selects the monitor"
            );
        }
        if let Some(mode) = self.mode {
            tracing::warn!(%mode, "The display cannot use the saved video mode now, so fullscreen uses the current mode");
        }
    }

    /// `None` is the monitor of the window and its current mode.
    pub(crate) fn remove_from(&self, values: &mut DisplayValues) {
        if values.fullscreen_mode == self.mode {
            values.fullscreen_mode = None;
        }
        values.monitor = values
            .monitor
            .take()
            .filter(|id| !self.monitors.contains(id));
    }

    /// The player selected these values from the lists, so they are there.
    pub(crate) fn found(&mut self, patch: &DisplayPatch) {
        if patch.mode == self.mode {
            self.mode = None;
        }
        if let Some(id) = &patch.monitor {
            self.found_monitor(id);
        }
    }

    /// The window is on this monitor.
    pub(crate) fn found_monitor(&mut self, id: &str) {
        self.monitors.retain(|monitor| monitor != id);
    }
}
