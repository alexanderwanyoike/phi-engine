use thiserror::Error;

use crate::frame_limit::FrameLimit;

/// A frame limit that is not 0 and is less than `FrameLimit::MIN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a frame limit must be 0 (no limit) or at least {min}, not {0}", min = FrameLimit::MIN)]
pub struct FrameLimitError(pub u32);
