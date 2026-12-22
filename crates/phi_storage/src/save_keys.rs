use crate::game_folder::folder_name;
use crate::slot_id::SlotId;

/// The keys of the saves of one game. All games on one web origin share the storage, so each
/// key has the name of its game.
#[derive(Debug)]
pub(crate) struct SaveKeys {
    prefix: String,
}

impl SaveKeys {
    pub(crate) fn new(game: &str) -> Self {
        Self {
            prefix: format!("phi/{}/saves/", folder_name(game)),
        }
    }

    pub(crate) fn save(&self, id: &SlotId) -> String {
        format!("{}{}/{}", self.prefix, id.file, id.slot)
    }

    pub(crate) fn damaged(&self, id: &SlotId, number: u32) -> String {
        format!("{}{}/{}", self.prefix, id.file, id.damaged_name(number))
    }

    /// The slot of a key. A slot name has no dot, so a damaged copy is not a slot.
    pub(crate) fn slot(&self, key: &str) -> Option<SlotId> {
        let (file, slot) = key.strip_prefix(&self.prefix)?.split_once('/')?;
        Some(SlotId {
            file: file.parse().ok()?,
            slot: slot.parse().ok()?,
        })
    }
}
