use phi_storage::SettingsState;
use serde::Serialize;
use serde_json::Value;

/// The settings of the player, for an agent.
#[derive(Serialize)]
pub(crate) struct SettingsAnswer {
    /// The values that a save writes.
    pub(crate) settings: Value,
    /// What happened to the last save, as `Settings.saveState` of a script gives it.
    pub(crate) save_state: SettingsState,
}
