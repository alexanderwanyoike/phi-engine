use phi_core::World;
use phi_storage::{SettingsActions, SettingsState, Storage};

use crate::command_error::CommandError;

/// The state of the last save for the step data.
pub(crate) fn save_state(world: &World) -> SettingsState {
    world
        .get_resource::<Storage>()
        .map_or(SettingsState::None, Storage::settings_state)
}

/// A settings file that the store cannot write is not a fault of the scripts, and an error would
/// stop a game in a page. The next step gives the scripts the state of the save.
pub(crate) fn save(world: &mut World) -> Result<(), CommandError> {
    let actions = actions(world)?;
    if let Err(error) = (actions.save)(world) {
        tracing::warn!(%error, "The store did not save the settings");
    }
    Ok(())
}

/// Puts the start values of the game back.
pub(crate) fn reset(world: &mut World) -> Result<(), CommandError> {
    let actions = actions(world)?;
    (actions.reset)(world);
    Ok(())
}

fn actions(world: &World) -> Result<SettingsActions, CommandError> {
    world
        .get_resource::<SettingsActions>()
        .copied()
        .ok_or(CommandError::NoSettingsActions)
}
