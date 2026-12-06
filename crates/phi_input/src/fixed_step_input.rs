use std::collections::HashMap;

use crate::button_record::ButtonRecord;
use crate::devices::KeyCode;
use crate::step_buttons::StepButtons;

/// The input of the fixed steps: the step counter and the button states of the actions and
/// the keys in the fixed steps.
#[derive(Debug, Default)]
pub(crate) struct FixedStepInput {
    /// The number of the last fixed step.
    step: u64,
    actions: StepButtons<String>,
    keys: StepButtons<KeyCode>,
    /// A fixed step of this frame took the action and key levels of the frame.
    levels_collected: bool,
}

impl FixedStepInput {
    /// Keeps the action and key levels of this frame for the next fixed step, once in each
    /// frame.
    pub(crate) fn collect<'a>(
        &mut self,
        actions: &HashMap<String, bool>,
        keys: impl Iterator<Item = &'a KeyCode>,
    ) {
        if self.levels_collected {
            return;
        }
        self.levels_collected = true;
        let down_actions = actions
            .iter()
            .filter(|(_, &down)| down)
            .map(|(name, _)| name.clone())
            .collect();
        self.actions.collect(down_actions);
        self.keys.collect(keys.copied().collect());
    }

    /// Starts the next fixed step with the collected levels.
    pub(crate) fn begin(&mut self) {
        self.step += 1;
        self.actions.begin_step(self.step);
        self.keys.begin_step(self.step);
    }

    pub(crate) fn end_frame(&mut self) {
        self.levels_collected = false;
    }

    pub(crate) fn step(&self) -> u64 {
        self.step
    }

    pub(crate) fn action(&self, action: &str) -> ButtonRecord {
        self.actions.record(action)
    }

    pub(crate) fn key(&self, key: KeyCode) -> ButtonRecord {
        self.keys.record(&key)
    }
}
