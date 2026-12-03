use serde::{Deserialize, Serialize};

/// The new value of a control in a change event. Scripts get it as a JSON boolean or number.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UiValue {
    /// On or off, for a toggle.
    Bool(bool),
    /// The value of a slider.
    Number(f32),
    /// The index of the selected option of a choice.
    Index(usize),
}
