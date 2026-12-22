use std::io::ErrorKind;

use crate::save_data::SaveData;

/// What a game gets from a slot, from its last save or from the backup.
#[derive(Debug, Clone, Copy)]
pub enum LoadedSave<'a> {
    /// The slot has no data.
    New,
    Good(&'a SaveData),
    /// The slot has only damaged data. The next save keeps the damaged file with a new name.
    Recovered,
    /// A newer Phi wrote the data. The slot takes no save until a delete.
    Newer,
    /// Nobody saw the data, so the slot takes no save in this run.
    Failed {
        reason: ErrorKind,
    },
}
