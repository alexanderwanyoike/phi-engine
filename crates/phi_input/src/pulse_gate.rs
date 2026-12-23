use phi_core::{PauseReason, Time, World};

use crate::state::InputState;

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

impl PulseGate {
    /// The gate of the time and the focus in this world.
    pub fn of(world: &World) -> Self {
        let focused = world
            .get_resource::<InputState>()
            .is_none_or(InputState::is_focused);
        let time = world.get_resource::<Time>();
        // `Time.paused` keeps the reason `Game` when a load starts in a game pause.
        let loading = time.is_some_and(|time| time.loading_held);
        match time.and_then(|time| time.paused) {
            _ if !focused || loading => Self::Closed,
            Some(PauseReason::Loading | PauseReason::Focus) => Self::Closed,
            Some(PauseReason::Game) => Self::GamePause,
            None => Self::Open,
        }
    }
}
