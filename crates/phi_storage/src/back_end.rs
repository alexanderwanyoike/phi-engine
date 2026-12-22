use std::collections::BTreeMap;
use std::io;

use crate::save_folder::SaveFolder;
use crate::save_folders::SaveFolders;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_target::StorageTarget;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// Where the store keeps the text of the save slots.
#[derive(Debug)]
pub(crate) enum BackEnd {
    Memory,
    Files(SaveFolder),
}

impl BackEnd {
    pub(crate) fn new(target: StorageTarget, game: &str) -> Self {
        match target {
            StorageTarget::Memory => Self::Memory,
            StorageTarget::Folders { data } => Self::Files(SaveFolder::new(&data, game)),
        }
    }

    /// The slots that have data at the start of the game.
    pub(crate) fn read_slots(&self) -> (BTreeMap<SlotId, SaveSlot>, SaveFolders) {
        match self {
            Self::Memory => Default::default(),
            Self::Files(folder) => folder.read_slots(),
        }
    }

    pub(crate) fn write(&self, job: &WriteJob) -> WriteState {
        match self {
            Self::Memory => WriteState::Saved,
            Self::Files(folder) => folder.write(job),
        }
    }

    pub(crate) fn delete(&self, id: &SlotId) -> Result<(), io::ErrorKind> {
        match self {
            Self::Memory => Ok(()),
            Self::Files(folder) => folder.delete(id),
        }
    }
}
