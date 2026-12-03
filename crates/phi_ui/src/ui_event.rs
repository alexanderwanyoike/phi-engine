use serde::{Deserialize, Serialize};

use crate::{ElementId, UiEventKind};

/// An action of the player on one element. Scripts get it as `{ "id": 3, "kind": "press" }`
/// or `{ "id": 4, "kind": "change", "value": true }`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UiEvent {
    pub id: ElementId,
    #[serde(flatten)]
    pub kind: UiEventKind,
}
