use std::collections::BTreeMap;
use std::io::ErrorKind;

use crate::save_name::SaveName;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;

/// The folders of the saves, also the ones with no slot. A folder that Phi could not list at
/// the start of the game can have good saves that the store does not know.
#[derive(Debug, Default)]
pub(crate) struct SaveFolders {
    /// Why Phi could not list the folder of all saves.
    pub(crate) all_saves: Option<ErrorKind>,
    /// Each save with the reason if Phi could not list its folder.
    pub(crate) saves: BTreeMap<SaveName, Option<ErrorKind>>,
}

impl SaveFolders {
    /// An error if the slot can have a save that the store does not know.
    pub(crate) fn check(&self, id: &SlotId) -> Result<(), StorageError> {
        let (folder, reason) = if let Some(reason) = self.all_saves {
            ("saves".to_owned(), reason)
        } else if let Some(Some(reason)) = self.saves.get(&id.file) {
            (format!("saves/{}", id.file), *reason)
        } else {
            return Ok(());
        };
        Err(StorageError::Unlisted {
            id: id.clone(),
            folder,
            reason,
        })
    }
}
