use std::fmt;

use crate::loaded_save::LoadedSave;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::write_end::WriteEnd;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The place where the store keeps the text of the save slots. A back end that ends each write
/// at once has no writes to poll, to finish or to stop.
pub(crate) trait BackEnd: fmt::Debug {
    /// What the game gets from a slot that the store does not have.
    fn load_missing(&self) -> LoadedSave<'static> {
        LoadedSave::New
    }

    fn write(&mut self, job: WriteJob) -> WriteState;

    fn delete(&mut self, id: &SlotId) -> Result<(), StorageError>;

    /// The writes that ended since the last call.
    fn poll(&mut self) -> Vec<WriteEnd> {
        Vec::new()
    }

    /// Waits until each write has ended.
    fn finish(&mut self) -> Vec<WriteEnd> {
        Vec::new()
    }

    /// Waits until the slot has no write, and gives the save that waited and did not start.
    fn stop_slot(&mut self, _id: &SlotId) -> (Vec<WriteEnd>, Option<WriteJob>) {
        (Vec::new(), None)
    }
}
