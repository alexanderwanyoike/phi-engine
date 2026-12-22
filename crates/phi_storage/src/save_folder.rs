use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::folder_sync::sync_folder;
use crate::game_folder::game_folder;
use crate::locked_file_retry::LockedFileRetry;
use crate::save_data::SaveData;
use crate::save_folders::SaveFolders;
use crate::save_name::SaveName;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::stored_copy::StoredCopy;
use crate::write_state::WriteState;

/// The save files of one game, as `<save>/<slot>.json` in its `saves` folder.
#[derive(Debug, Clone)]
pub(crate) struct SaveFolder {
    path: PathBuf,
}

impl SaveFolder {
    pub(crate) fn new(user_folder: &Path, game: &str) -> Self {
        Self {
            path: game_folder(user_folder, game).join("saves"),
        }
    }

    pub(crate) fn read_slots(&self) -> (BTreeMap<SlotId, SaveSlot>, SaveFolders) {
        let mut slots = BTreeMap::new();
        let mut folders = SaveFolders::default();
        let paths = match entries(&self.path) {
            Ok(paths) => paths,
            // The game has no saves yet.
            Err(error)
                if error.kind() == io::ErrorKind::NotFound && !is_broken_link(&self.path) =>
            {
                Vec::new()
            }
            Err(error) => {
                log_list_error(&self.path, &error);
                folders.all_saves = Some(error.kind());
                Vec::new()
            }
        };
        for (name, folder) in paths {
            let Ok(file) = name.parse::<SaveName>() else {
                continue;
            };
            let files = entries(&folder);
            if let Err(error) = &files {
                log_list_error(&folder, error);
            }
            let reason = files.as_ref().err().map(io::Error::kind);
            folders.saves.insert(file.clone(), reason);
            for slot in files
                .iter()
                .flatten()
                .filter_map(|(name, _)| slot_name(name))
            {
                let file = file.clone();
                slots
                    .entry(SlotId { file, slot })
                    .or_insert_with_key(|id| self.read_slot(id));
            }
        }
        (slots, folders)
    }

    pub(crate) fn read_slot(&self, id: &SlotId) -> SaveSlot {
        SaveSlot {
            main: read_copy(&self.main_file(id)),
            backup: read_copy(&self.backup_file(id)),
            write: WriteState::Idle,
            ..SaveSlot::default()
        }
    }

    /// Removes the backup and then the save. In the other order, the next start would load the
    /// old backup if the process ended between the two.
    pub(crate) fn delete(&self, id: &SlotId) -> Result<(), io::ErrorKind> {
        let mut is_changed = false;
        for path in [self.backup_file(id), self.main_file(id)] {
            match LockedFileRetry::run(|| std::fs::remove_file(&path)) {
                Ok(()) => is_changed = true,
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    tracing::error!(path = %path.display(), %error, "Cannot delete the save file");
                    return Err(error.kind());
                }
            }
        }
        if is_changed {
            // Without this, a deleted save can come back after a loss of power.
            sync_folder(&self.of_slot(id));
        }
        Ok(())
    }

    /// The folder of all slots of one save.
    pub(crate) fn of_slot(&self, id: &SlotId) -> PathBuf {
        self.path.join(id.file.as_str())
    }

    pub(crate) fn main_file(&self, id: &SlotId) -> PathBuf {
        self.of_slot(id).join(format!("{}.json", id.slot))
    }

    pub(crate) fn backup_file(&self, id: &SlotId) -> PathBuf {
        self.of_slot(id).join(format!("{}.bak.json", id.slot))
    }

    pub(crate) fn bad_file(&self, id: &SlotId, number: u32) -> PathBuf {
        self.of_slot(id)
            .join(format!("{}.json", id.damaged_name(number)))
    }
}

/// The slot of the name of a save file or of its backup. A slot name has no dot, so a damaged
/// copy or a temporary file is not a slot.
fn slot_name(file: &str) -> Option<SaveName> {
    let name = file.strip_suffix(".json")?;
    name.strip_suffix(".bak").unwrap_or(name).parse().ok()
}

fn read_copy(path: &Path) -> StoredCopy {
    match read_text(path) {
        Ok(text) => StoredCopy::from_text(&text, path.display()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => StoredCopy::Absent,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Cannot read the save file");
            let reason = error.kind();
            StoredCopy::Unreadable { reason }
        }
    }
}

/// The text of the file. A file that is too large gives only its first part, which is still too
/// large. This also holds for a file that grows during the read.
fn read_text(path: &Path) -> io::Result<Vec<u8>> {
    let mut text = Vec::new();
    let limit = SaveData::MAX_FILE_BYTES as u64 + 1;
    File::open(path)?.take(limit).read_to_end(&mut text)?;
    Ok(text)
}

/// The names and the paths of the entries of a folder. A name that is not Unicode cannot be a
/// save.
fn entries(folder: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        if let Ok(name) = entry.file_name().into_string() {
            entries.push((name, entry.path()));
        }
    }
    Ok(entries)
}

/// True if the path, or a parent of it, is a link to a place that is not there, such as a drive
/// that is not connected.
fn is_broken_link(path: &Path) -> bool {
    let mut parts = path.ancestors();
    let last_part = parts.find(|part| part.symlink_metadata().is_ok());
    last_part.is_some_and(|part| !part.exists())
}

fn log_list_error(folder: &Path, error: &io::Error) {
    tracing::error!(path = %folder.display(), %error, "Cannot list the save folder");
}
