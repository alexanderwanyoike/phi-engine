use phi_core::Vec2;
use phi_input::{InputState, MouseButton};

use crate::{DirectionRepeat, ElementId, FocusScope, NavDirection, UiAction, UiEvent, UiViewport};

/// The resource that keeps the element with the focus, which the UI actions move and press.
#[derive(Debug, Default)]
pub struct UiFocus {
    focused: Option<ElementId>,
    /// The repeat of each direction, in the order of `NavDirection::ALL`.
    repeats: [DirectionRepeat; 4],
    /// The mouse position of the last frame in normalized device coordinates, which a new
    /// window size does not change.
    mouse: Option<Vec2>,
    /// The element under the mouse when the player pressed the left button.
    press_target: Option<ElementId>,
}

impl UiFocus {
    pub fn focused(&self) -> Option<ElementId> {
        self.focused
    }

    /// Moves the focus with the input of this frame, and gives the events that it makes.
    /// A modal scope holds back the game actions, so that the game does not see a press in
    /// the menu.
    pub(crate) fn update(
        &mut self,
        input: &mut InputState,
        scope: &FocusScope,
        viewport: &UiViewport,
        dt: f32,
    ) -> Vec<UiEvent> {
        if self.focused.is_some_and(|id| !scope.contains(id)) {
            self.focused = None;
        }
        if scope.is_modal() && self.focused.is_none() {
            self.focused = scope.first();
        }
        for (index, direction) in NavDirection::ALL.into_iter().enumerate() {
            let down = input.is_action_pressed(direction.action().name());
            if self.repeats[index].update(down, dt) {
                self.move_focus(scope, direction);
            }
        }
        let mut events = Vec::new();
        if input.is_action_just_pressed(UiAction::Accept.name()) {
            events.extend(self.focused.and_then(|id| activate(scope, id)));
        }
        events.extend(self.follow_mouse(input, scope, viewport));
        if scope.is_modal() {
            input.hold_back_actions(&UiAction::names());
        }
        events
    }

    /// Moves the focus to the element under a moving mouse. Activates an element when the
    /// player presses and releases the left button on it.
    fn follow_mouse(
        &mut self,
        input: &InputState,
        scope: &FocusScope,
        viewport: &UiViewport,
    ) -> Option<UiEvent> {
        let ndc = input.mouse_ndc();
        let point = Vec2::new(
            (ndc.x + 1.0) / 2.0 * viewport.width as f32,
            (1.0 - ndc.y) / 2.0 * viewport.height as f32,
        );
        let under = scope.at(point);
        // The first position is where the mouse was before the game, not a move.
        let moved = self.mouse.is_some_and(|last| last != ndc);
        self.mouse = Some(ndc);
        if moved && under.is_some() {
            self.focused = under;
        }
        if input.is_mouse_just_pressed(MouseButton::Left) {
            self.press_target = under;
            if under.is_some() {
                self.focused = under;
            }
        }
        if input.is_mouse_just_released(MouseButton::Left) {
            let target = self.press_target.take();
            return under
                .filter(|&id| target == Some(id))
                .and_then(|id| activate(scope, id));
        }
        None
    }

    /// The first move gives the focus to the first element.
    fn move_focus(&mut self, scope: &FocusScope, direction: NavDirection) {
        self.focused = match self.focused {
            None => scope.first(),
            Some(id) => scope.next(id, direction).or(Some(id)),
        };
    }
}

/// The event of the accept action or of a click on an element.
fn activate(scope: &FocusScope, id: ElementId) -> Option<UiEvent> {
    scope.control(id).map(|control| UiEvent {
        id,
        kind: control.activate(),
    })
}
