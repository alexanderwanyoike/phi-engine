use crate::vibration_status::VibrationStatus;

/// A pulse that a script or a tool played, with the levels before the strength of the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoggedPulse {
    /// The fixed step of the call.
    pub step: u64,
    pub low: f32,
    pub high: f32,
    pub seconds: f32,
    /// The status of the gamepad and the strength at the call. A closed gate does not show in it.
    pub status: VibrationStatus,
}
