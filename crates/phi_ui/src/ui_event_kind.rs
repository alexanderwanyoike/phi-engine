use serde::{Deserialize, Serialize};

use crate::UiValue;

/// What the player did to an element.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiEventKind {
    Press,
    /// The player gave a control a new value. The element keeps its old value until the
    /// scripts set the new one, because the scripts own the properties of their elements.
    Change {
        value: UiValue,
    },
}
