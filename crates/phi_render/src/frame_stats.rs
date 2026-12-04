use serde::{Deserialize, Serialize};

/// Statistics from a renderer with no GPU types.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FrameStats {
    /// Pipelines that the renderer made after its initial warm-up.
    pub pipelines_made_during_play: u64,
}
