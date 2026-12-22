use std::collections::BTreeMap;
use std::io;

use crate::save_folder::SaveFolder;
use crate::save_folders::SaveFolders;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_target::StorageTarget;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;
use crate::writer::Writer;

/// Where the store keeps the text of the save slots.
#[derive(Debug)]
pub(crate) enum BackEnd {
    Memory,
    Files { folder: SaveFolder, writer: Writer },
}

impl BackEnd {
    pub(crate) fn new(target: StorageTarget, game: &str) -> Self {
        match target {
            StorageTarget::Memory => Self::Memory,
            StorageTarget::Folders { data } => {
                let folder = SaveFolder::new(&data, game);
                Self::Files {
                    writer: Writer::new(folder.clone()),
                    folder,
                }
            }
        }
    }

    /// The slots that have data at the start of the game.
    pub(crate) fn read_slots(&self) -> (BTreeMap<SlotId, SaveSlot>, SaveFolders) {
        match self {
            Self::Memory => Default::default(),
            Self::Files { folder, .. } => folder.read_slots(),
        }
    }

    pub(crate) fn write(&mut self, job: WriteJob) -> WriteState {
        match self {
            Self::Memory => WriteState::Saved,
            Self::Files { writer, .. } => writer.write(job),
        }
    }

    pub(crate) fn delete(&self, id: &SlotId) -> Result<(), io::ErrorKind> {
        match self {
            Self::Memory => Ok(()),
            Self::Files { folder, .. } => folder.delete(id),
        }
    }

    pub(crate) fn poll(&mut self) -> Vec<(SlotId, WriteState)> {
        match self {
            Self::Memory => Vec::new(),
            Self::Files { writer, .. } => writer.poll(),
        }
    }

    pub(crate) fn finish(&mut self) -> Vec<(SlotId, WriteState)> {
        match self {
            Self::Memory => Vec::new(),
            Self::Files { writer, .. } => writer.finish(),
        }
    }

    pub(crate) fn stop_slot(&mut self, id: &SlotId) -> Vec<(SlotId, WriteState)> {
        match self {
            Self::Memory => Vec::new(),
            Self::Files { writer, .. } => writer.stop_slot(id),
        }
    }
}
