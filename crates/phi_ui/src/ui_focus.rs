use phi_core::Vec2;
use phi_input::{InputState, MouseButton};

use crate::{
    ControlPart, DirectionRepeat, ElementId, FocusScope, NavDirection, UiAction, UiEvent,
    UiEventKind, UiViewport,
};

/// The resource that keeps the element with the focus, which the UI actions move and press.
#[derive(Debug, Default)]
pub struct UiFocus {
    focused: Option<ElementId>,
    /// The repeat of each direction, in the order of `NavDirection::ALL`.
    repeats: [DirectionRepeat; 4],
    /// The value of `InputState::mouse_moves()` that the last frame read.
    mouse_moves: Option<u64>,
    /// The element and its part under the mouse when the player pressed the left button.
    press_target: Option<(ElementId, ControlPart)>,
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
        let mut events = Vec::new();
        for (index, direction) in NavDirection::ALL.into_iter().enumerate() {
            let down = input.is_action_pressed(direction.action().name());
            if self.repeats[index].update(down, dt) {
                events.extend(self.move_or_step(scope, direction));
            }
        }
        if input.is_action_just_pressed(UiAction::Accept.name()) {
            let control = self.focused.and_then(|id| Some((id, scope.control(id)?)));
            events.extend(control.and_then(|(id, control)| event(id, control.activate())));
        }
        events.extend(self.follow_mouse(input, scope, viewport));
        if scope.is_modal() {
            input.hold_back_actions(&UiAction::names());
        }
        events
    }

    /// Moves the focus to the element under a moving mouse. Activates an element when the
    /// player presses and releases the left button on it. A press on the track of a slider
    /// sets its value, and so does each move until the release.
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
        let moves = input.mouse_moves();
        let moved = self.mouse_moves.is_some_and(|last| last != moves);
        self.mouse_moves = Some(moves);
        // The release ends a drag, but the mouse can also move in the frame of the release.
        let released = input.is_mouse_just_released(MouseButton::Left);
        let dragged = match self.press_target {
            Some((id, ControlPart::Track))
                if released || input.is_mouse_down(MouseButton::Left) =>
            {
                Some(id)
            }
            _ => None,
        };
        if let Some(id) = dragged {
            if released {
                self.press_target = None;
            }
            return if moved {
                slide(scope, id, point.x)
            } else {
                None
            };
        }
        if moved {
            if let Some((id, _)) = under {
                self.focused = Some(id);
            }
        }
        if input.is_mouse_just_pressed(MouseButton::Left) {
            self.press_target = under;
            let (id, part) = under?;
            self.focused = Some(id);
            return match part {
                ControlPart::Track => slide(scope, id, point.x),
                ControlPart::Body | ControlPart::Previous | ControlPart::Next => None,
            };
        }
        if released {
            let target = self.press_target.take();
            let (id, part) = under.filter(|&hit| target == Some(hit))?;
            return event(id, scope.control(id)?.click(part));
        }
        None
    }

    /// Changes the focused control when it takes the direction. Moves the focus when it does
    /// not. The first move gives the focus to the first element.
    fn move_or_step(&mut self, scope: &FocusScope, direction: NavDirection) -> Option<UiEvent> {
        let Some(id) = self.focused else {
            self.focused = scope.first();
            return None;
        };
        match scope.control(id) {
            Some(control) if control.takes(direction) => event(id, control.step(direction)),
            _ => {
                self.focused = scope.next(id, direction).or(Some(id));
                None
            }
        }
    }
}

fn event(id: ElementId, kind: Option<UiEventKind>) -> Option<UiEvent> {
    kind.map(|kind| UiEvent { id, kind })
}

/// The change of a press or a drag on the track of a slider.
fn slide(scope: &FocusScope, id: ElementId, x: f32) -> Option<UiEvent> {
    let control = scope.control(id)?;
    event(id, control.slide(scope.part(id)?, x))
}
