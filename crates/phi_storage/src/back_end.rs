use std::collections::BTreeMap;
use std::io;

#[cfg(not(target_arch = "wasm32"))]
use crate::save_folder::SaveFolder;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_target::StorageTarget;

/// Where the store keeps the text of the save slots.
#[derive(Debug)]
pub(crate) enum BackEnd {
    Memory,
    #[cfg(not(target_arch = "wasm32"))]
    Files(SaveFolder),
}

impl BackEnd {
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unused_variables, reason = "only a folder has the name of the game")
    )]
    pub(crate) fn new(target: StorageTarget, game: &str) -> Self {
        match target {
            StorageTarget::Memory => Self::Memory,
            #[cfg(not(target_arch = "wasm32"))]
            StorageTarget::Folders { data } => Self::Files(SaveFolder::new(&data, game)),
        }
    }

    /// The slots that have data at the start of the game.
    pub(crate) fn read_slots(&self) -> BTreeMap<SlotId, SaveSlot> {
        match self {
            Self::Memory => BTreeMap::new(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Files(folder) => folder.read_slots(),
        }
    }

    pub(crate) fn write(&self, id: &SlotId, text: &str) -> Result<(), io::ErrorKind> {
        match self {
            Self::Memory => Ok(()),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Files(folder) => folder.write(id, text),
        }
    }

    pub(crate) fn delete(&self, id: &SlotId) -> Result<(), io::ErrorKind> {
        match self {
            Self::Memory => Ok(()),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Files(folder) => folder.delete(id),
        }
    }
}
