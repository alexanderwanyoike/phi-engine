use std::collections::BTreeMap;

use crate::back_end::BackEnd;
use crate::save_folders::SaveFolders;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;

/// A back end with the slots and the save folders that it has at the start of the game.
#[derive(Debug)]
pub(crate) struct OpenedSaves {
    pub(crate) back_end: Box<dyn BackEnd>,
    pub(crate) slots: BTreeMap<SlotId, SaveSlot>,
    pub(crate) folders: SaveFolders,
}

impl OpenedSaves {
    pub(crate) fn empty(back_end: impl BackEnd + 'static) -> Self {
        Self {
            back_end: Box::new(back_end),
            slots: BTreeMap::new(),
            folders: SaveFolders::default(),
        }
    }
}
