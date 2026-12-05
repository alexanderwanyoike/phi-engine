use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::frame_limit_error::FrameLimitError;

/// The largest number of frames in each second, or no limit. In a file and in RPC it is a
/// number, and `0` is no limit, because a TOML file has no null value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct FrameLimit(Option<NonZeroU32>);

impl FrameLimit {
    pub const NONE: Self = Self(None);
    /// A lower limit makes frames longer than `LONGEST_FRAME_SECONDS`, so the game would run
    /// slower.
    pub const MIN: u32 = 20;
    /// The window host counts a longer frame, such as a scene load, as this long.
    pub const LONGEST_FRAME_SECONDS: f32 = 1.0 / Self::MIN as f32;

    /// The frames in each second, or `None` for no limit.
    pub fn per_second(self) -> Option<NonZeroU32> {
        self.0
    }
}

impl TryFrom<u32> for FrameLimit {
    type Error = FrameLimitError;

    fn try_from(per_second: u32) -> Result<Self, Self::Error> {
        match per_second {
            0 => Ok(Self::NONE),
            too_low if too_low < Self::MIN => Err(FrameLimitError(too_low)),
            limit => Ok(Self(NonZeroU32::new(limit))),
        }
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
