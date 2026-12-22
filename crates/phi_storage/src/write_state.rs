/// The state of the last save of a slot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum WriteState {
    /// This run saved nothing in the slot.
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

#[cfg(not(target_arch = "wasm32"))]
impl WriteState {
    pub(crate) fn writer_stopped() -> Self {
        Self::Failed {
            reason: "the writer of the save files stopped".to_owned(),
        }
    }
}
