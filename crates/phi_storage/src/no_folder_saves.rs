use crate::back_end::BackEnd;
use crate::settings_error::SettingsError;
use crate::settings_job::SettingsJob;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::write_end::WriteEnd;
use crate::write_error::WriteError;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The user has no home folder, so the saves are only in the memory of the store. No save can
/// be there from before, so a slot is new and not failed.
#[derive(Debug)]
pub(crate) struct NoFolderSaves;

impl BackEnd for NoFolderSaves {
    fn write(&mut self, job: WriteJob) -> WriteState {
        let error = WriteError::NoUserFolder(job.id.clone());
        WriteEnd::failed(job.id, error, None).state
    }

    fn write_settings(&mut self, _job: SettingsJob) -> WriteState {
        SettingsError::NoUserFolder.into()
    }

    fn delete(&mut self, _id: &SlotId) -> Result<(), StorageError> {
        Ok(())
    }
}
