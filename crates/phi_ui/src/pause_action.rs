use phi_core::{PauseReason, Time, World};
use phi_input::InputState;

use crate::{UiAction, UiTree};

/// Pauses a running game and resumes a game that the game paused, on each press of the pause
/// action. A pause for a lost focus stays until the focus comes back. While a modal layer is
/// visible, its menu handles the press, because Escape is also `ui_back` and a submenu must
/// not resume the game when it goes back.
pub(crate) fn toggle_pause(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .is_some_and(|input| input.is_action_just_pressed(UiAction::Pause.name()));
    let modal = world
        .get_resource::<UiTree>()
        .is_some_and(UiTree::has_visible_modal);
    if !pressed || modal {
        return;
    }
    let time = world.resource_or_default::<Time>();
    time.paused = match time.paused {
        None => Some(PauseReason::Game),
        Some(PauseReason::Game) => None,
        Some(reason @ (PauseReason::Focus | PauseReason::Loading)) => Some(reason),
    };
}
