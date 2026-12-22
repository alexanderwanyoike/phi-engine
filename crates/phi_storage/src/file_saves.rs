use std::path::Path;

use crate::back_end::BackEnd;
use crate::file_end::FileEnd;
use crate::loaded_save::LoadedSave;
use crate::opened_saves::OpenedSaves;
use crate::save_folder::SaveFolder;
use crate::settings_folder::SettingsFolder;
use crate::settings_job::SettingsJob;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;
use crate::writer::Writer;

/// The saves and the settings of one game in files.
#[derive(Debug)]
pub(crate) struct FileSaves {
    folder: SaveFolder,
    writer: Writer,
}

impl FileSaves {
    pub(crate) fn open(game_folder: &Path, settings: SettingsFolder) -> OpenedSaves {
        let folder = SaveFolder::new(game_folder);
        let settings_at_start = settings.read();
        let (slots, folders) = folder.read_slots();
        let writer = Writer::new(folder.clone(), settings, slots.keys().cloned().collect());
        OpenedSaves {
            back_end: Box::new(Self { folder, writer }),
            slots,
            folders,
            settings: settings_at_start,
        }
    }
}

impl BackEnd for FileSaves {
    fn write(&mut self, job: WriteJob) -> WriteState {
        self.writer.write(job)
    }

    fn write_settings(&mut self, job: SettingsJob) -> WriteState {
        self.writer.write_settings(job)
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

    fn poll(&mut self) -> Vec<FileEnd> {
        self.writer.poll()
    }

    fn finish(&mut self) -> Vec<FileEnd> {
        self.writer.finish()
    }

    fn stop_slot(&mut self, id: &SlotId) -> (Vec<FileEnd>, Option<WriteJob>) {
        self.writer.stop_slot(id)
    }
}
