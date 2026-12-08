use std::collections::HashSet;

use crate::button_states::ButtonStates;

/// The actions that synthetic overrides set, from playtests or RPC and MCP agents. They keep
/// their states as the button states of a device, so that a synthetic tap also gets its press
/// frame.
#[derive(Debug, Default)]
pub(crate) struct SyntheticActions {
    names: HashSet<String>,
    states: ButtonStates<String>,
}

impl SyntheticActions {
    pub(crate) fn set(&mut self, name: String, pressed: bool) {
        self.names.insert(name.clone());
        self.states.set(name, pressed);
    }

    /// The state of the action in this frame, or `None` if no override sets the action.
    pub(crate) fn get(&self, name: &str) -> Option<bool> {
        self.names.get(name).map(|name| self.states.is_down(name))
    }

    /// Each action that an override sets, with its state in this frame.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&String, bool)> {
        self.names
            .iter()
            .map(|name| (name, self.states.is_down(name)))
    }

    pub(crate) fn waiting_presses(&self) -> impl Iterator<Item = (&String, u8)> {
        self.names.iter().filter_map(|name| {
            let frames = self.states.waiting_press_frames(name);
            (frames != 0).then_some((name, frames))
        })
    }

    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn end_frame(&mut self) {
        self.states.end_update();
    }
}
