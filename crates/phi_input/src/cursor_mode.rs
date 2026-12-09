use serde::{Deserialize, Serialize};

/// The cursor mode that the game requests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorMode {
    #[default]
    Free,
    Hidden,
    Locked,
}
