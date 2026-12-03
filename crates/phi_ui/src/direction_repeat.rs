/// The time before a held direction moves the focus again, in seconds.
const FIRST_REPEAT: f32 = 0.4;
/// The time between the next moves of a held direction, in seconds.
const NEXT_REPEAT: f32 = 0.12;

/// Repeats a held direction key or stick, as a held key repeats in a text field.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct DirectionRepeat {
    /// The time since the press, while the direction is held.
    held: Option<f32>,
    next_move: f32,
}

impl DirectionRepeat {
    /// Gives true on the frame of the press and on each repeat.
    pub(crate) fn update(&mut self, down: bool, dt: f32) -> bool {
        if !down {
            self.held = None;
            return false;
        }
        match &mut self.held {
            None => {
                self.held = Some(0.0);
                self.next_move = FIRST_REPEAT;
                true
            }
            Some(held) => {
                *held += dt;
                let repeat = *held >= self.next_move;
                if repeat {
                    self.next_move += NEXT_REPEAT;
                }
                repeat
            }
        }
    }
}
