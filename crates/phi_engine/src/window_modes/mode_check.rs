use std::time::Duration;

use phi_render::DisplayMode;
use web_time::Instant;

/// A monitor that must have this mode soon. A system can ignore a change with no error, and it
/// can also take some time for it.
#[derive(Debug)]
pub(super) struct ModeCheck {
    pub(super) monitor_id: String,
    pub(super) mode: DisplayMode,
    pub(super) end: Instant,
    pub(super) reason: CheckReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CheckReason {
    /// The game asked for the mode, so a different mode is a refusal.
    Enter,
    /// The desktop gets its mode back.
    Leave,
}

impl ModeCheck {
    pub(super) const TIME: Duration = Duration::from_secs(1);
}
