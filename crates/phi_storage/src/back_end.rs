use std::fmt;
use std::io::ErrorKind;

use crate::file_end::FileEnd;
use crate::loaded_save::LoadedSave;
use crate::save_slot::SaveSlot;
use crate::settings_error::SettingsError;
use crate::settings_job::SettingsJob;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::stored_copy::StoredCopy;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The place where the store keeps the text of the save slots and of the settings. A back end
/// that ends each write at once has no writes to poll, to finish or to stop.
pub(crate) trait BackEnd: fmt::Debug {
    /// What the game gets from a slot that the store does not have.
    fn load_missing(&self) -> LoadedSave<'static> {
        LoadedSave::New
    }

    fn write(&mut self, job: WriteJob) -> WriteState;

    fn write_settings(&mut self, job: SettingsJob) -> WriteState;

    fn delete(&mut self, id: &SlotId) -> Result<(), StorageError>;

    /// The error for a save in a slot with data that nobody saw. The backup can stop the save
    /// only if Phi could read the main file.
    fn unreadable(&self, id: SlotId, slot: &SaveSlot, reason: ErrorKind) -> StorageError {
        let file = match slot.main {
            StoredCopy::Unreadable { .. } => id.main_file(),
            _ => id.backup_file(),
        };
        StorageError::Unreadable { id, file, reason }
    }

    /// The error for a save of settings that nobody saw.
    fn unreadable_settings(&self, reason: ErrorKind) -> SettingsError {
        SettingsError::Unreadable { reason }
    }

    /// The writes that ended since the last call.
    fn poll(&mut self) -> Vec<FileEnd> {
        Vec::new()
    }

    /// Waits until each write has ended.
    fn finish(&mut self) -> Vec<FileEnd> {
        Vec::new()
    }

    /// Waits until the slot has no write, and gives the save that waited and did not start.
    fn stop_slot(&mut self, _id: &SlotId) -> (Vec<FileEnd>, Option<WriteJob>) {
        (Vec::new(), None)
    }
}
