use crate::UiEvent;

/// The resource that holds the element events of this frame, until the scripts take them.
#[derive(Debug, Default)]
pub struct UiEvents {
    events: Vec<UiEvent>,
}

impl UiEvents {
    pub fn events(&self) -> &[UiEvent] {
        &self.events
    }

    /// Removes the events, so that each one reaches the scripts once.
    pub fn take(&mut self) -> Vec<UiEvent> {
        std::mem::take(&mut self.events)
    }

    /// Replaces the events of the last frame.
    pub(crate) fn set(&mut self, events: Vec<UiEvent>) {
        self.events = events;
    }
}
