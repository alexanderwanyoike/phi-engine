use std::num::NonZeroU32;

use phi_storage::{LoadedSave, SlotId, SlotState, Storage};
use serde::Serialize;

/// One slot in the answers of the save methods.
#[derive(Serialize)]
pub(crate) struct SaveEntry<'a> {
    file: &'a str,
    slot: &'a str,
    /// The version of the data that the game can use, or `None` with no such data.
    version: Option<NonZeroU32>,
    /// The number of bytes of the JSON text of the data.
    size: Option<usize>,
    #[serde(flatten)]
    state: SlotState,
}

impl<'a> SaveEntry<'a> {
    pub(crate) fn read(storage: &Storage, id: &'a SlotId) -> Self {
        let save = match storage.load(id) {
            Ok(LoadedSave::Good(save)) => Some(save),
            _ => None,
        };
        Self {
            file: id.file.as_str(),
            slot: id.slot.as_str(),
            version: save.map(|save| save.version),
            size: save.map(|save| save.data.get().len()),
            state: storage.state(id),
        }
    }
}
