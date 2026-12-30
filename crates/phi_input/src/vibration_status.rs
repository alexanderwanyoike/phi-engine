use serde::Serialize;

/// Tells if the active gamepad and the strength of the player permit a pulse. When more than one
/// reason is true, the first one in this order is the status. A closed `PulseGate` does not show
/// in it, so a ready gamepad in a window with no focus is `Ready`, but no pulse plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum VibrationStatus {
    /// This platform or browser cannot vibrate a gamepad.
    Unsupported,
    #[default]
    NoGamepad,
    /// The active gamepad has no motors.
    NoMotors,
    /// The player set the strength to 0.
    Off,
    Ready,
}
