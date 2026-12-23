/// What the state of the game permits for the pulses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PulseGate {
    /// The game runs with the focus. A pulse starts and plays.
    #[default]
    Open,
    /// The game paused itself. The pulses from before the pause end, and a new pulse plays.
    GamePause,
    /// The window has no focus, or a load is held. All pulses end, and none starts.
    Closed,
}
