use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Two changes (one tap) can wait for each button. docs/ARCHITECTURE.md gives the reason.
const MAX_WAITING_CHANGES: usize = 2;

/// The buttons that are down in this update and in the last update. An update is a frame or a
/// fixed step.
///
/// Each update shows at most one change of a button, and a later change of the same button
/// waits for the next update. Thus a tap that starts and ends before one update shows a press
/// update and then a release update.
#[derive(Debug)]
pub(crate) struct ButtonStates<T> {
    down: HashSet<T>,
    prev: HashSet<T>,
    /// The changes of each button that wait for the next updates, from the oldest.
    waiting: HashMap<T, VecDeque<bool>>,
    /// Buttons that the player holds but that read as released until their release.
    ignored: HashSet<T>,
}

impl<T> Default for ButtonStates<T> {
    fn default() -> Self {
        Self {
            down: HashSet::new(),
            prev: HashSet::new(),
            waiting: HashMap::new(),
            ignored: HashSet::new(),
        }
    }
}

impl<T: Clone + Eq + Hash> ButtonStates<T> {
    pub(crate) fn set(&mut self, button: T, pressed: bool) {
        if !pressed {
            self.ignored.remove(&button);
        } else if self.ignored.contains(&button) {
            return;
        }
        if self.latest(&button) == pressed {
            return;
        }
        // A button with waiting changes always changed in this update, because `end_update`
        // shows a waiting change.
        let changed_this_update = self.down.contains(&button) != self.prev.contains(&button);
        if changed_this_update {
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
            .chain(&self.ignored)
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

    /// Tells if the button changes when the player holds it now.
    pub(crate) fn is_new_press(&self, button: &T) -> bool {
        !self.latest(button) && !self.ignored.contains(button)
    }

    /// Bit n marks a press that appears after n + 1 frame ends.
    pub(crate) fn waiting_press_frames(&self, button: &T) -> u8 {
        self.waiting.get(button).map_or(0, |changes| {
            changes
                .iter()
                .enumerate()
                .fold(0, |frames, (n, pressed)| frames | (u8::from(*pressed) << n))
        })
    }

    /// Releases all buttons at once, with no waiting change.
    pub(crate) fn release_all(&mut self) {
        self.down.clear();
        self.waiting.clear();
        self.ignored.clear();
    }

    /// The button counts again only after its release and a new press.
    pub(crate) fn ignore_until_release(&mut self, button: T) {
        self.ignored.insert(button);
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

    /// Each button that this update shows a change of, with its new state.
    pub(crate) fn changes(&self) -> impl Iterator<Item = (&T, bool)> {
        self.down
            .symmetric_difference(&self.prev)
            .map(|button| (button, self.down.contains(button)))
    }

    /// Keeps the state of this update as the last update, and shows the oldest waiting change
    /// of each button.
    pub(crate) fn end_update(&mut self) {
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
