/// Tells if a pulse can play on the active gamepad. When more than one reason is true, the first
/// one in this order is the status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
