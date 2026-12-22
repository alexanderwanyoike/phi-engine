use phi_storage::SettingsState;
use serde::Serialize;
use serde_json::Value;

use crate::display_answer::DisplayAnswer;

/// The settings of the player, for an agent.
#[derive(Serialize)]
pub(crate) struct SettingsAnswer<'a> {
    /// The values that a save writes.
    pub(crate) settings: Value,
    /// What happened to the last save, as `Settings.saveState` of a script gives it.
    pub(crate) save_state: SettingsState,
    /// The window change of a reset that waits for a confirm. A save before the confirm writes the
    /// old window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) display: Option<DisplayAnswer<'a>>,
}
