use crate::bad_copy::BadCopy;
use crate::stored_copy::StoredCopy;

/// Where a write put the saves that it replaces.
pub(crate) struct OldSave {
    /// The backup file, which is the old save if that save was good.
    pub(crate) backup: StoredCopy,
    /// The copies of the saves that are still in their place.
    pub(crate) copies: Vec<BadCopy>,
}
