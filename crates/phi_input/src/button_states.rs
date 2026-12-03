use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Two changes (one tap) can wait for each button. docs/ARCHITECTURE.md gives the reason.
const MAX_WAITING_CHANGES: usize = 2;

/// The buttons of one device that are down in this frame and in the last frame.
///
/// Each frame shows at most one change of a button, and a later change of the same button
/// waits for the next frame. Thus a tap that starts and ends before one frame update shows a
/// press frame and then a release frame.
#[derive(Debug)]
pub(crate) struct ButtonStates<T> {
    down: HashSet<T>,
    prev: HashSet<T>,
    /// The changes of each button that wait for the next frames, from the oldest.
    waiting: HashMap<T, VecDeque<bool>>,
}

impl<T> Default for ButtonStates<T> {
    fn default() -> Self {
        Self {
            down: HashSet::new(),
            prev: HashSet::new(),
            waiting: HashMap::new(),
        }
    }
}

impl<T: Clone + Eq + Hash> ButtonStates<T> {
    pub(crate) fn set(&mut self, button: T, pressed: bool) {
        if self.latest(&button) == pressed {
            return;
        }
        // A button with waiting changes always changed in this frame, because `end_frame`
        // shows a waiting change.
        let changed_this_frame = self.down.contains(&button) != self.prev.contains(&button);
        if changed_this_frame {
            let changes = self.waiting.entry(button).or_default();
            // The new change cancels the last waiting change, so the latest state stays right.
            if changes.len() == MAX_WAITING_CHANGES {
                changes.pop_back();
            } else {
                changes.push_back(pressed);
            }
        } else {
            self.show(button, pressed);
        }
    }

    /// Sets each button to the state of `pressed`, which holds all the buttons that are down.
    pub(crate) fn set_all(&mut self, pressed: &HashSet<T>) {
        let known: Vec<T> = self
            .down
            .iter()
            .chain(self.waiting.keys())
            .chain(pressed)
            .cloned()
            .collect();
        for button in known {
            let down = pressed.contains(&button);
            self.set(button, down);
        }
    }

    /// The state of the button after all its changes, also the waiting ones.
    pub(crate) fn latest(&self, button: &T) -> bool {
        match self.waiting.get(button).and_then(VecDeque::back) {
            Some(&pressed) => pressed,
            None => self.down.contains(button),
        }
    }

    /// Releases all buttons at once, with no waiting change.
    pub(crate) fn release_all(&mut self) {
        self.down.clear();
        self.waiting.clear();
    }

    pub(crate) fn is_down(&self, button: &T) -> bool {
        self.down.contains(button)
    }

    pub(crate) fn is_just_pressed(&self, button: &T) -> bool {
        self.down.contains(button) && !self.prev.contains(button)
    }

    pub(crate) fn is_just_released(&self, button: &T) -> bool {
        !self.down.contains(button) && self.prev.contains(button)
    }

    pub(crate) fn down(&self) -> impl Iterator<Item = &T> {
        self.down.iter()
    }

    /// Keeps the state of this frame as the last frame, and shows the oldest waiting change
    /// of each button.
    pub(crate) fn end_frame(&mut self) {
        self.prev.clone_from(&self.down);
        let mut next = Vec::new();
        self.waiting.retain(|button, changes| {
            if let Some(pressed) = changes.pop_front() {
                next.push((button.clone(), pressed));
            }
            !changes.is_empty()
        });
        for (button, pressed) in next {
            self.show(button, pressed);
        }
    }

    fn show(&mut self, button: T, pressed: bool) {
        if pressed {
            self.down.insert(button);
        } else {
            self.down.remove(&button);
        }
    }
}
