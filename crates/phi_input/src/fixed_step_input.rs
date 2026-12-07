use std::collections::HashMap;

use phi_core::Vec2;

use crate::button_record::ButtonRecord;
use crate::devices::KeyCode;
use crate::step_buttons::StepButtons;

/// The input of the fixed steps: the step counter, the button states of the actions and the
/// keys in the fixed steps, and the mouse movement of each fixed step.
///
/// The input of a frame goes to the fixed steps only if the game is not paused at the start
/// of the frame. This is the test that `App::tick` uses to add the frame time to the game
/// time, so the input follows the game time:
///
/// - A frame that starts paused gives its input to no step, also if the game resumes in the
///   frame. Thus the press that resumes the game does not act in the game. If a key stays
///   down, the first frame that starts running gives its level, and the next step shows the
///   press.
/// - A frame that starts running gives its input to the steps, also if the game pauses in the
///   frame. If the pause comes before a fixed step of the frame, the input waits for the
///   first step after the pause, as the time of the frame does. Thus no press is lost.
///
/// The first fixed step of a frame takes all the mouse movement that waits, and a second
/// step in the same frame gets zero. Thus the sum of the step movement is the sum of the
/// movement of the frames that give their input to the steps, except the movement that a
/// modal layer drops.
#[derive(Debug, Default)]
pub(crate) struct FixedStepInput {
    /// The number of the last fixed step.
    step: u64,
    actions: StepButtons<String>,
    keys: StepButtons<KeyCode>,
    /// The mouse movement that no fixed step took yet.
    mouse_carry: Vec2,
    mouse_delta: Vec2,
    /// The fixed steps take no more levels of this frame: a step took them, or the frame
    /// started paused.
    frame_done: bool,
}

impl FixedStepInput {
    /// Keeps the action and key levels and the mouse movement of this frame for the next fixed
    /// step, once in each frame.
    pub(crate) fn collect<'a>(
        &mut self,
        actions: &HashMap<String, bool>,
        keys: impl Iterator<Item = &'a KeyCode>,
        mouse_delta: Vec2,
    ) {
        if self.frame_done {
            return;
        }
        self.frame_done = true;
        let down_actions = actions
            .iter()
            .filter(|(_, &down)| down)
            .map(|(name, _)| name.clone())
            .collect();
        self.actions.collect(down_actions);
        self.keys.collect(keys.copied().collect());
        self.mouse_carry += mouse_delta;
    }

    /// Starts the next fixed step with the collected levels and mouse movement.
    pub(crate) fn begin(&mut self) {
        self.step += 1;
        self.actions.begin_step(self.step);
        self.keys.begin_step(self.step);
        self.mouse_delta = std::mem::take(&mut self.mouse_carry);
    }

    /// Drops the mouse movement that waits and the movement of the last step.
    pub(crate) fn hold_back_mouse(&mut self) {
        self.mouse_carry = Vec2::ZERO;
        self.mouse_delta = Vec2::ZERO;
    }

    pub(crate) fn start_frame(&mut self) {
        self.frame_done = false;
    }

    /// Gives the levels of this frame to no fixed step, for a frame that starts paused.
    pub(crate) fn skip_frame(&mut self) {
        self.frame_done = true;
    }

    pub(crate) fn step(&self) -> u64 {
        self.step
    }

    /// Each action that a fixed step showed a press of.
    pub(crate) fn pressed_actions(&self) -> impl Iterator<Item = &String> {
        self.actions.pressed_buttons()
    }

    pub(crate) fn action(&self, action: &str) -> ButtonRecord {
        self.actions.record(action)
    }

    pub(crate) fn key(&self, key: KeyCode) -> ButtonRecord {
        self.keys.record(&key)
    }

    pub(crate) fn mouse_delta(&self) -> Vec2 {
        self.mouse_delta
    }
}
