use std::io;

use thiserror::Error;

use crate::slot_id::SlotId;

/// Why the store did not change a slot. The slot stays as it was.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("cannot write {id}: {source}")]
    Write { id: SlotId, source: io::Error },
}
