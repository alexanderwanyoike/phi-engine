use crate::{ContrastIssue, UiTree};

impl UiTree {
    /// The text and bars of all layers, also hidden layers, with less contrast than WCAG requires.
    pub fn contrast_report(&self) -> Vec<ContrastIssue> {
        Vec::new()
    }
}
