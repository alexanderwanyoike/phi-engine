use std::time::Duration;

/// How a display change becomes a kept value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Confirm {
    /// The old values come back if nobody confirms the change in this time.
    Within { seconds: f32 },
}

impl Confirm {
    pub const DEFAULT_SECONDS: f32 = 15.0;

    pub(crate) fn wait(self) -> Duration {
        let Self::Within { seconds } = self;
        Duration::from_secs_f32(seconds)
    }
}

impl Default for Confirm {
    fn default() -> Self {
        Self::Within {
            seconds: Self::DEFAULT_SECONDS,
        }
    }
}
