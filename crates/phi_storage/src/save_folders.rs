use std::collections::BTreeMap;
use std::io::ErrorKind;

use crate::save_name::SaveName;
use crate::slot_id::SlotId;
use crate::storage_error::{unlisted, StorageError};
use crate::unseen_saves::UnseenSaves;

/// The folder of all saves, inside the folder of the game.
const ALL_SAVES: &str = "saves";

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
    /// The reason if the slot can have a save that the store does not know.
    pub(crate) fn reason(&self, id: &SlotId) -> Option<ErrorKind> {
        self.all_saves
            .or_else(|| self.saves.get(&id.file).copied().flatten())
    }

    /// An error if the slot can have a save that the store does not know.
    pub(crate) fn check(&self, id: &SlotId) -> Result<(), StorageError> {
        let Some(reason) = self.reason(id) else {
            return Ok(());
        };
        let folder = match self.all_saves {
            Some(_) => ALL_SAVES.to_owned(),
            None => save_folder(&id.file),
        };
        Err(StorageError::Unlisted {
            id: id.clone(),
            folder,
            reason,
        })
    }

    pub(crate) fn unseen(&self) -> Vec<UnseenSaves> {
        let unseen = |file, folder: &str, reason| UnseenSaves {
            file,
            reason: unlisted(folder, reason),
            takes_saves: false,
        };
        if let Some(reason) = self.all_saves {
            return vec![unseen(None, ALL_SAVES, reason)];
        }
        let saves = self.saves.iter();
        saves
            .filter_map(|(file, reason)| {
                reason.map(|reason| unseen(Some(file.clone()), &save_folder(file), reason))
            })
            .collect()
    }
}

fn save_folder(file: &SaveName) -> String {
    format!("{ALL_SAVES}/{file}")
}
