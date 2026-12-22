use crate::settings_error::SettingsError;

/// The state of the last save of a slot or of the settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum WriteState {
    /// This run saved nothing there.
    #[default]
    Idle,
    /// The new data is in memory, and the writer has it.
    Saving,
    Saved,
    /// The file is from a newer version of the game or of Phi, so the store wrote nothing.
    Newer,
    /// The new data stays in memory, and the old files stay as they were.
    Failed {
        reason: String,
    },
}

impl From<SettingsError> for WriteState {
    fn from(error: SettingsError) -> Self {
        tracing::warn!(%error, "The settings were not saved");
        Self::Failed {
            reason: error.to_string(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl WriteState {
    pub(crate) fn writer_stopped() -> Self {
        Self::Failed {
            reason: "the writer of the save files stopped".to_owned(),
        }
    }
}
