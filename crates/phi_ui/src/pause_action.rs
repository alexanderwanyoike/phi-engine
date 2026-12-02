use phi_core::{PauseReason, Time, World};
use phi_input::InputState;

use crate::UiAction;

/// Pauses a running game and resumes a game that the game paused, on each press of the pause
/// action. A pause for a lost focus stays until the focus comes back.
pub(crate) fn toggle_pause(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .is_some_and(|input| input.is_action_just_pressed(UiAction::Pause.name()));
    if !pressed {
        return;
    }
    let time = world.resource_or_default::<Time>();
    time.paused = match time.paused {
        None => Some(PauseReason::Game),
        Some(PauseReason::Game) => None,
        Some(PauseReason::Focus) => Some(PauseReason::Focus),
    };
}
