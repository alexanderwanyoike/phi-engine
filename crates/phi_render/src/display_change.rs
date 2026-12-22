use serde::Serialize;

/// The state of the last display change that needs a confirm.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "change", rename_all = "snake_case")]
pub enum DisplayChange {
    /// The game started with these values, or the last change asked for the values that the
    /// display had.
    None,
    /// The old values come back when the time ends.
    Waiting {
        seconds_left: f32,
    },
    Kept,
    Reverted {
        reason: RevertReason,
    },
}

/// Why the old display values came back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RevertReason {
    /// The player or a tool asked for the old values.
    Player,
    /// Nobody confirmed the change in time.
    Timeout,
    /// The system refused the mode.
    Refused,
    /// The window closed during the wait.
    WindowLost,
}
