use std::num::NonZeroU32;

use crate::slot_id::SlotId;

/// One save for a file.
#[derive(Debug)]
pub(crate) struct WriteJob {
    pub(crate) id: SlotId,
    /// The version of the game data.
    pub(crate) version: NonZeroU32,
    /// The complete text of the file.
    pub(crate) text: String,
}
