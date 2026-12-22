use crate::back_end::BackEnd;
use crate::settings_job::SettingsJob;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// Saves that go away with the store, which has their data already.
#[derive(Debug)]
pub(crate) struct MemorySaves;

impl BackEnd for MemorySaves {
    fn write(&mut self, _job: WriteJob) -> WriteState {
        WriteState::Saved
    }

    fn write_settings(&mut self, _job: SettingsJob) -> WriteState {
        WriteState::Saved
    }

    fn delete(&mut self, _id: &SlotId) -> Result<(), StorageError> {
        Ok(())
    }
}
