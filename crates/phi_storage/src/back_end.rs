use std::collections::BTreeMap;

#[cfg(test)]
use crate::browser_saves::BrowserSaves;
#[cfg(test)]
use crate::key_store::KeyStore;
use crate::loaded_save::LoadedSave;
use crate::save_folder::SaveFolder;
use crate::save_folders::SaveFolders;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::storage_target::StorageTarget;
use crate::write_end::WriteEnd;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;
use crate::writer::Writer;

/// Where the store keeps the text of the save slots.
#[derive(Debug)]
pub(crate) enum BackEnd {
    Memory,
    #[cfg(test)]
    Browser(BrowserSaves),
    Files {
        folder: SaveFolder,
        writer: Writer,
    },
}

impl BackEnd {
    /// The back end with the slots and the save folders that it has at the start of the game.
    pub(crate) fn open(
        target: StorageTarget,
        game: &str,
    ) -> (Self, BTreeMap<SlotId, SaveSlot>, SaveFolders) {
        match target {
            StorageTarget::Memory => (Self::Memory, BTreeMap::new(), SaveFolders::default()),
            StorageTarget::Folders { data } => {
                let folder = SaveFolder::new(&data, game);
                let (slots, folders) = folder.read_slots();
                let writer = Writer::new(folder.clone(), slots.keys().cloned().collect());
                (Self::Files { folder, writer }, slots, folders)
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn open_browser(
        store: Box<dyn KeyStore>,
        game: &str,
    ) -> (Self, BTreeMap<SlotId, SaveSlot>, SaveFolders) {
        let mut folders = SaveFolders::default();
        match BrowserSaves::open(store, game) {
            Ok((saves, slots)) => {
                let names = slots.keys().map(|id| (id.file.clone(), None));
                folders.saves.extend(names);
                (Self::Browser(saves), slots, folders)
            }
            Err(_) => (Self::Memory, BTreeMap::new(), folders),
        }
    }

    pub(crate) fn write(&mut self, job: WriteJob) -> WriteState {
        match self {
            Self::Memory => WriteState::Saved,
            #[cfg(test)]
            Self::Browser(saves) => match saves.write(&job) {
                Ok(()) => WriteState::Saved,
                Err(error) => WriteEnd::failed(job.id, error, None).state,
            },
            Self::Files { writer, .. } => writer.write(job),
        }
    }

    pub(crate) fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        match self {
            Self::Memory => Ok(()),
            #[cfg(test)]
            Self::Browser(saves) => saves.delete(id),
            Self::Files { folder, writer } => {
                let is_empty = || matches!(folder.read_slot(id).load(), LoadedSave::New);
                if !writer.knows(id) && !is_empty() {
                    return Err(StorageError::Unknown(id.clone()));
                }
                folder.delete(id).map_err(|reason| StorageError::Delete {
                    id: id.clone(),
                    reason,
                })?;
                writer.forget(id);
                Ok(())
            }
        }
    }

    pub(crate) fn poll(&mut self) -> Vec<WriteEnd> {
        match self {
            Self::Memory => Vec::new(),
            #[cfg(test)]
            Self::Browser(_) => Vec::new(),
            Self::Files { writer, .. } => writer.poll(),
        }
    }

    pub(crate) fn finish(&mut self) -> Vec<WriteEnd> {
        match self {
            Self::Memory => Vec::new(),
            #[cfg(test)]
            Self::Browser(_) => Vec::new(),
            Self::Files { writer, .. } => writer.finish(),
        }
    }

    pub(crate) fn stop_slot(&mut self, id: &SlotId) -> (Vec<WriteEnd>, Option<WriteJob>) {
        match self {
            Self::Memory => (Vec::new(), None),
            #[cfg(test)]
            Self::Browser(_) => (Vec::new(), None),
            Self::Files { writer, .. } => writer.stop_slot(id),
        }
    }
}
