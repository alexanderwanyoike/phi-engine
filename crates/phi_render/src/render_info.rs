use serde::{Deserialize, Serialize};

use crate::RenderLevel;

/// The rendering level and adapter in use by the game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderInfo {
    pub level: RenderLevel,
    pub adapter: String,
}
