use std::sync::Arc;

use crate::save_data::SaveData;
use crate::slot_id::SlotId;
use crate::stored_copy::StoredCopy;
use crate::write_error::WriteError;
use crate::write_state::WriteState;

/// What a write did with the files of its slot.
#[derive(Debug)]
pub(crate) struct WriteEnd {
    pub(crate) id: SlotId,
    pub(crate) state: WriteState,
    /// The backup file after the write. `None` if the write did not change the files.
    pub(crate) backup: Option<StoredCopy>,
    /// The refused saves of the job, which the new save replaced.
    pub(crate) replaced: Vec<Arc<SaveData>>,
}

impl WriteEnd {
    pub(crate) fn failed(id: SlotId, error: WriteError, backup: Option<StoredCopy>) -> Self {
        tracing::warn!(%error, "The game was not saved");
        Self {
            id,
            state: error.into(),
            backup,
            replaced: Vec::new(),
        }
    }

    /// Removes the marks that this write used. The same data can have a newer mark.
    pub(crate) fn remove_replaced(&self, refused: &mut Vec<Arc<SaveData>>) {
        refused.retain(|mark| !self.replaced.iter().any(|old| Arc::ptr_eq(mark, old)));
    }

    /// The end of a write in a thread that stopped with a fault.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn stopped(id: SlotId) -> Self {
        Self {
            id,
            state: WriteState::writer_stopped(),
            backup: None,
            replaced: Vec::new(),
        }
    }
}
