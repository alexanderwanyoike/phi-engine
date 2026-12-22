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
    /// The saves that the game could not use. A main file that has one of them is a damaged file.
    pub(crate) refused: Vec<Arc<SaveData>>,
}

impl WriteJob {
    /// The slot that the job replaces, with a refused main copy as a damaged one. It gives an
    /// error if the job must not replace the slot. A slot is known if the store read or wrote it.
    pub(crate) fn check_old_save(
        &self,
        mut slot: SaveSlot,
        is_known: bool,
    ) -> Result<SaveSlot, WriteError> {
        let id = || self.id.clone();
        let is_refused = |main: &SaveData| self.refused.iter().any(|save| main.is_same(save));
        if matches!(&slot.main, StoredCopy::Good(main) if is_refused(main)) {
            slot.main = StoredCopy::Damaged;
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
