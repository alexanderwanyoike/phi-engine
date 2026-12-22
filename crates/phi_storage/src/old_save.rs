use std::path::PathBuf;

use crate::stored_copy::StoredCopy;

/// Where a write put the save that it replaces.
#[derive(Debug)]
pub(crate) struct OldSave {
    /// The backup file, which is the old save if that save was good.
    pub(crate) backup: StoredCopy,
    /// The new copy of the old save, if that save was damaged.
    pub(crate) damaged_copy: Option<PathBuf>,
}
