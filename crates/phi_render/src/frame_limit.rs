use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

/// The largest number of frames in each second, or no limit. In a file and in RPC it is a
/// number, and `0` is no limit, because a TOML file has no null value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u32", into = "u32")]
pub struct FrameLimit(Option<NonZeroU32>);

impl FrameLimit {
    pub const NONE: Self = Self(None);

    /// The frames in each second, or `None` for no limit.
    pub fn per_second(self) -> Option<NonZeroU32> {
        self.0
    }
}

impl From<u32> for FrameLimit {
    fn from(per_second: u32) -> Self {
        Self(NonZeroU32::new(per_second))
    }
}

impl From<FrameLimit> for u32 {
    fn from(limit: FrameLimit) -> Self {
        limit.0.map_or(0, NonZeroU32::get)
    }
}
