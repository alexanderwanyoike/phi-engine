use serde::{Deserialize, Serialize};

/// Statistics from a renderer with no GPU types.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FrameStats {
    /// Render pipeline creations observed after initial warm-up.
    pub pipelines_made_during_play: u64,
}
