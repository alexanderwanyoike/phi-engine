use std::io;

use phi_json::JsonError;
use thiserror::Error;

use crate::save_data::SaveData;
use crate::slot_id::SlotId;

/// Why the store did not change a slot. The slot stays as it was.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error(
        "cannot save {id}: the data has {size} bytes, and a slot has at most {}",
        SaveData::MAX_BYTES
    )]
    TooLarge { id: SlotId, size: usize },
    /// Phi could not read this data at the next start.
    #[error("cannot save {id}: {source}")]
    Json { id: SlotId, source: JsonError },
    #[error("cannot write {id}: {source}")]
    Write { id: SlotId, source: io::Error },
}
