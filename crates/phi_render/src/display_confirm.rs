use std::time::Duration;

use crate::display_error::DisplayError;

/// How a display change becomes a kept value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Confirm {
    /// The old values come back if nobody confirms the change in this time.
    Within { seconds: f32 },
    /// The change is a kept value at once. Only a tool uses this, because a player must see a
    /// prompt.
    NotNeeded,
}

impl Confirm {
    pub const DEFAULT_SECONDS: f32 = 15.0;
    pub const MIN_SECONDS: f32 = 5.0;
    pub const MAX_SECONDS: f32 = 60.0;

    /// The time of the wait, or `None` for no wait.
    pub(crate) fn wait(self) -> Result<Option<Duration>, DisplayError> {
        match self {
            Self::NotNeeded => Ok(None),
            Self::Within { seconds }
                if (Self::MIN_SECONDS..=Self::MAX_SECONDS).contains(&seconds) =>
            {
                Ok(Some(Duration::from_secs_f32(seconds)))
            }
            Self::Within { seconds } => Err(DisplayError::ConfirmSeconds(seconds)),
        }
    }
}

impl Default for Confirm {
    fn default() -> Self {
        Self::Within {
            seconds: Self::DEFAULT_SECONDS,
        }
    }
}
