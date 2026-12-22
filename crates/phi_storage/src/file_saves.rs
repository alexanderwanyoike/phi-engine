use std::path::Path;

use crate::back_end::BackEnd;
use crate::loaded_save::LoadedSave;
use crate::opened_saves::OpenedSaves;
use crate::save_folder::SaveFolder;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::write_end::WriteEnd;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;
use crate::writer::Writer;

/// The saves of one game in a folder of the user.
#[derive(Debug)]
pub(crate) struct FileSaves {
    folder: SaveFolder,
    writer: Writer,
}

impl FileSaves {
    pub(crate) fn open(user_folder: &Path, game: &str) -> OpenedSaves {
        let folder = SaveFolder::new(user_folder, game);
        let (slots, folders) = folder.read_slots();
        let writer = Writer::new(folder.clone(), slots.keys().cloned().collect());
        OpenedSaves {
            back_end: Box::new(Self { folder, writer }),
            slots,
            folders,
        }
    }
}

impl BackEnd for FileSaves {
    fn write(&mut self, job: WriteJob) -> WriteState {
        self.writer.write(job)
    }

    fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        let is_empty = || matches!(self.folder.read_slot(id).load(), LoadedSave::New);
        if !self.writer.knows(id) && !is_empty() {
            return Err(StorageError::Unknown(id.clone()));
        }
        self.folder
            .delete(id)
            .map_err(|reason| StorageError::Delete {
                id: id.clone(),
                reason,
            })?;
        self.writer.forget(id);
        Ok(())
    }

    fn poll(&mut self) -> Vec<WriteEnd> {
        self.writer.poll()
    }

    fn finish(&mut self) -> Vec<WriteEnd> {
        self.writer.finish()
    }

    fn stop_slot(&mut self, id: &SlotId) -> (Vec<WriteEnd>, Option<WriteJob>) {
        self.writer.stop_slot(id)
    }
}
