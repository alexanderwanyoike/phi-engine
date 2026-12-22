use serde::Serialize;

use crate::write_state::WriteState;

/// What happened to the last save of the settings. The scripts and the agent tools get it in this
/// form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum SettingsState {
    /// The game saved no settings in this run.
    None,
    /// The write of the last save did not end yet.
    Saving,
    Saved,
    Failed {
        reason: String,
    },
}

impl From<&WriteState> for SettingsState {
    fn from(write: &WriteState) -> Self {
        match write {
            // A newer settings file gets a different name, so it does not stop a save.
            WriteState::Idle | WriteState::Newer => Self::None,
            WriteState::Saving => Self::Saving,
            WriteState::Saved => Self::Saved,
            WriteState::Failed { reason } => Self::Failed {
                reason: reason.clone(),
            },
        }
    }
}
