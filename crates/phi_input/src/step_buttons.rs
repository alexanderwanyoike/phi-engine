use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::button_record::ButtonRecord;
use crate::button_states::ButtonStates;

/// The buttons of the fixed steps, with the step of the last press and release of each button.
///
/// The fixed steps use the rules of the frames: each step shows at most one change of a
/// button, and a later change waits for the next step. Thus each frame level reaches the steps
/// once, also when a frame has no fixed step or more than one.
#[derive(Debug)]
pub(crate) struct StepButtons<T> {
    states: ButtonStates<T>,
    /// The buttons that are down in each frame that no step took yet, from the oldest.
    levels: Vec<HashSet<T>>,
    pressed_steps: HashMap<T, u64>,
    released_steps: HashMap<T, u64>,
}

impl<T> Default for StepButtons<T> {
    fn default() -> Self {
        Self {
            states: ButtonStates::default(),
            levels: Vec::new(),
            pressed_steps: HashMap::new(),
            released_steps: HashMap::new(),
        }
    }
}

impl<T: Clone + Eq + Hash> StepButtons<T> {
    /// Keeps the buttons that are down in a frame for the next fixed step.
    pub(crate) fn collect(&mut self, down: HashSet<T>) {
        // Frames that are shorter than a fixed step run no step. Equal levels in a row change no
        // button, so only a change adds a level, and the list does not grow while a button is
        // held.
        if self.levels.last() != Some(&down) {
            self.levels.push(down);
        }
    }

    /// Ends the last step, gives the new step the collected frame levels, and records the
    /// presses and releases that the new step shows.
    pub(crate) fn begin_step(&mut self, step: u64) {
        self.states.end_update();
        for down in self.levels.drain(..) {
            self.states.set_all(&down);
        }
        for (button, down) in self.states.changes() {
            let steps = if down {
                &mut self.pressed_steps
            } else {
                &mut self.released_steps
            };
            steps.insert(button.clone(), step);
        }
    }

    /// Each button that a fixed step showed a press of.
    pub(crate) fn pressed_buttons(&self) -> impl Iterator<Item = &T> {
        self.pressed_steps.keys()
    }

    pub(crate) fn record<Q>(&self, button: &Q) -> ButtonRecord
    where
        T: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        // Only a step that showed a press can show the button down or released.
        let Some((known, &pressed_step)) = self.pressed_steps.get_key_value(button) else {
            return ButtonRecord::default();
        };
        ButtonRecord {
            down: self.states.is_down(known),
            pressed: self.states.is_just_pressed(known),
            released: self.states.is_just_released(known),
            pressed_step: Some(pressed_step),
            released_step: self.released_steps.get(button).copied(),
        }
    }
}
