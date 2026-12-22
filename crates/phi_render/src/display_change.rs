/// The state of the last display change that needs a confirm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayChange {
    /// The game started with these values.
    None,
    /// The old values come back when the time ends.
    Waiting {
        seconds_left: f32,
    },
    Reverted {
        reason: RevertReason,
    },
}

/// Why the old display values came back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevertReason {
    /// Nobody confirmed the change in time.
    Timeout,
}
