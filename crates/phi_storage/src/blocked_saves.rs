use std::io::ErrorKind;

use crate::back_end::BackEnd;
use crate::loaded_save::LoadedSave;
use crate::settings_error::SettingsError;
use crate::settings_job::SettingsJob;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::write_end::WriteEnd;
use crate::write_error::WriteError;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The browser does not let the page use its storage, so the saves and the settings are only in
/// the memory of the game.
#[derive(Debug)]
pub(crate) struct BlockedSaves {
    pub(crate) reason: ErrorKind,
}

impl BackEnd for BlockedSaves {
    /// The player can have a save that nobody saw.
    fn load_missing(&self) -> LoadedSave<'static> {
        LoadedSave::Failed {
            reason: self.reason,
        }
    }

    fn write(&mut self, job: WriteJob) -> WriteState {
        let id = job.id.clone();
        let reason = self.reason;
        WriteEnd::failed(job.id, WriteError::Blocked { id, reason }, None).state
    }

    fn write_settings(&mut self, _job: SettingsJob) -> WriteState {
        let reason = self.reason;
        SettingsError::Blocked { reason }.into()
    }

    fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        Err(StorageError::Blocked {
            id: id.clone(),
            reason: self.reason,
        })
    }
}
