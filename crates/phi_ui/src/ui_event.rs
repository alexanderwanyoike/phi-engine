use serde::{Deserialize, Serialize};

use crate::{ElementId, UiEventKind};

/// An action of the player on one element. Scripts get it as `{ "id": 3, "kind": "press" }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiEvent {
    pub id: ElementId,
    pub kind: UiEventKind,
}
