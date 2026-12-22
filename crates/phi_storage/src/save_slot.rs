use crate::loaded_save::LoadedSave;
use crate::stored_copy::StoredCopy;
use crate::write_state::WriteState;

/// One slot of a save.
#[derive(Debug, Clone, Default)]
pub struct SaveSlot {
    /// The last save.
    pub main: StoredCopy,
    /// The last good save before it.
    pub backup: StoredCopy,
    pub write: WriteState,
    /// The revision of the store at the last change of this slot.
    pub(crate) revision: u64,
}

impl SaveSlot {
    /// Selects the newest copy that the game can use. A copy that has data that nobody can use
    /// now stops the selection, so that no save replaces it.
    pub fn load(&self) -> LoadedSave<'_> {
        match &self.main {
            StoredCopy::Good(save) => LoadedSave::Good(save),
            StoredCopy::NewerEnvelope => LoadedSave::Newer,
            StoredCopy::Unreadable { reason } => LoadedSave::Failed { reason: *reason },
            StoredCopy::Absent | StoredCopy::Damaged => self.load_backup(),
        }
    }

    /// What the game gets if it cannot use the main copy.
    pub fn load_backup(&self) -> LoadedSave<'_> {
        match &self.backup {
            StoredCopy::Good(save) => LoadedSave::Good(save),
            StoredCopy::NewerEnvelope => LoadedSave::Newer,
            StoredCopy::Unreadable { reason } => LoadedSave::Failed { reason: *reason },
            StoredCopy::Absent if matches!(self.main, StoredCopy::Absent) => LoadedSave::New,
            StoredCopy::Absent | StoredCopy::Damaged => LoadedSave::Recovered,
        }
    }
}
