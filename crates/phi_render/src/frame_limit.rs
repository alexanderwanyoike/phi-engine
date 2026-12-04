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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::FrameLimit;

    #[test]
    fn a_frame_limit_under_the_minimum_is_an_error() {
        // The window host makes a frame at most 0.05 s long, so a lower limit slows the game.
        let error = serde_json::from_value::<FrameLimit>(json!(10)).unwrap_err();

        assert!(error.to_string().contains("20"), "{error}");
    }

    #[test]
    fn the_minimum_and_zero_are_correct_frame_limits() {
        let minimum = serde_json::from_value::<FrameLimit>(json!(20)).unwrap();
        let none = serde_json::from_value::<FrameLimit>(json!(0)).unwrap();

        assert_eq!(minimum.per_second().map(|limit| limit.get()), Some(20));
        assert_eq!(none, FrameLimit::NONE);
    }
}
