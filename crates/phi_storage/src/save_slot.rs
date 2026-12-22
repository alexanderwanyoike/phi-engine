use crate::stored_copy::StoredCopy;

/// One slot of a save.
#[derive(Debug, Clone)]
pub struct SaveSlot {
    /// The last save.
    pub main: StoredCopy,
}
