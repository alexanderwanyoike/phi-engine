use phi_input::InputState;

use crate::{ElementId, FocusScope, NavDirection, UiAction, UiEvent, UiEventKind};

/// The resource that keeps the element with the focus, which the UI actions move and press.
#[derive(Debug, Default)]
pub struct UiFocus {
    focused: Option<ElementId>,
}

impl UiFocus {
    pub fn focused(&self) -> Option<ElementId> {
        self.focused
    }

    /// Moves the focus with the input of this frame, and gives the events that it makes.
    pub(crate) fn update(&mut self, input: &InputState, scope: &FocusScope) -> Vec<UiEvent> {
        if self.focused.is_some_and(|id| !scope.contains(id)) {
            self.focused = None;
        }
        for direction in NavDirection::ALL {
            if input.is_action_just_pressed(direction.action().name()) {
                self.move_focus(scope, direction);
            }
        }
        let mut events = Vec::new();
        if input.is_action_just_pressed(UiAction::Accept.name()) {
            if let Some(id) = self.focused {
                events.push(UiEvent {
                    id,
                    kind: UiEventKind::Press,
                });
            }
        }
        events
    }

    /// The first move gives the focus to the first element.
    fn move_focus(&mut self, scope: &FocusScope, direction: NavDirection) {
        self.focused = match self.focused {
            None => scope.first(),
            Some(id) => scope.next(id, direction).or(Some(id)),
        };
    }
}
