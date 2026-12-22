use std::num::NonZeroU32;
use std::sync::Arc;

use crate::loaded_save::LoadedSave;
use crate::save_data::SaveData;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::stored_copy::StoredCopy;
use crate::write_error::WriteError;

/// One save for a file.
#[derive(Debug)]
pub(crate) struct WriteJob {
    pub(crate) id: SlotId,
    /// The version of the game data.
    pub(crate) version: NonZeroU32,
    /// The complete text of the file.
    pub(crate) text: String,
    /// The saves that the game could not use. A file that has one of them is a damaged file.
    pub(crate) refused: Vec<Arc<SaveData>>,
}

impl WriteJob {
    /// True for a save that the game could not use.
    pub(crate) fn refuses(&self, copy: &StoredCopy) -> bool {
        matches!(copy, StoredCopy::Good(data) if self.refused.iter().any(|save| data.is_same(save)))
    }

    /// The slot that the job replaces, with each refused copy as a damaged one. It gives an
    /// error if the job must not replace the slot. A slot is known if the store read or wrote it.
    pub(crate) fn check_old_save(
        &self,
        mut slot: SaveSlot,
        is_known: bool,
    ) -> Result<SaveSlot, WriteError> {
        let id = || self.id.clone();
        for copy in [&mut slot.main, &mut slot.backup] {
            if self.refuses(copy) {
                *copy = StoredCopy::Damaged;
            }
        }
        match slot.load() {
            LoadedSave::Newer => Err(WriteError::Newer(id())),
            LoadedSave::Good(stored) if stored.version > self.version => {
                Err(WriteError::Newer(id()))
            }
            LoadedSave::Failed { reason } => Err(WriteError::Read { id: id(), reason }),
            LoadedSave::Good(_) | LoadedSave::Recovered if !is_known => {
                Err(WriteError::Unknown(id()))
            }
            LoadedSave::New | LoadedSave::Good(_) | LoadedSave::Recovered => Ok(slot),
        }
    }
}
