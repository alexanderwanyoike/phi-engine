use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use crate::envelope::{is_newer_form, read_envelope};
use crate::game_folder::game_folder;
use crate::save_data::SaveData;
use crate::save_name::SaveName;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::stored_copy::StoredCopy;
use crate::unlisted_folders::UnlistedFolders;

/// The save files of one game, as `<save>/<slot>.json` in its `saves` folder.
#[derive(Debug)]
pub(crate) struct SaveFolder {
    path: PathBuf,
}

impl SaveFolder {
    pub(crate) fn new(user_folder: &Path, game: &str) -> Self {
        Self {
            path: game_folder(user_folder, game).join("saves"),
        }
    }

    pub(crate) fn read_slots(&self) -> (BTreeMap<SlotId, SaveSlot>, UnlistedFolders) {
        let mut slots = BTreeMap::new();
        let mut unlisted = UnlistedFolders::default();
        let folders = entries(&self.path).unwrap_or_else(|reason| {
            unlisted.all_saves = Some(reason);
            Vec::new()
        });
        for (name, folder) in folders {
            let Ok(file) = name.parse::<SaveName>() else {
                continue;
            };
            let files = match entries(&folder) {
                Ok(files) => files,
                Err(reason) => {
                    unlisted.saves.insert(file, reason);
                    continue;
                }
            };
            for (name, path) in files {
                // A backup or a damaged copy has a dot in this part, so it is not a slot.
                let Some(Ok(slot)) = name.strip_suffix(".json").map(str::parse) else {
                    continue;
                };
                let file = file.clone();
                let main = read_copy(&path);
                slots.insert(SlotId { file, slot }, SaveSlot { main });
            }
        }
        (slots, unlisted)
    }

    pub(crate) fn write(&self, id: &SlotId, text: &str) -> Result<(), io::ErrorKind> {
        let path = self.main_file(id);
        replace_file(&self.folder(id), &path, text).map_err(|error| {
            tracing::error!(path = %path.display(), %error, "Cannot write the save file");
            error.kind()
        })
    }

    pub(crate) fn delete(&self, id: &SlotId) -> Result<(), io::ErrorKind> {
        let path = self.main_file(id);
        match std::fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                tracing::error!(path = %path.display(), %error, "Cannot delete the save file");
                Err(error.kind())
            }
            _ => Ok(()),
        }
    }

    /// The folder of all slots of one save.
    fn folder(&self, id: &SlotId) -> PathBuf {
        self.path.join(id.file.as_str())
    }

    fn main_file(&self, id: &SlotId) -> PathBuf {
        self.folder(id).join(format!("{}.json", id.slot))
    }
}

/// Writes a new file and puts it in the place of the old one, so that a write that stops
/// leaves the old file.
fn replace_file(folder: &Path, path: &Path, text: &str) -> io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let mut file = NamedTempFile::new_in(folder)?;
    file.write_all(text.as_bytes())?;
    file.persist(path)?;
    Ok(())
}

/// The largest file that Phi reads. A person can add some spaces to the file.
const MAX_FILE_BYTES: usize = SaveData::MAX_BYTES + 4096;

fn read_copy(path: &Path) -> StoredCopy {
    let text = match read_text(path) {
        Ok(text) => text,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Cannot read the save file");
            let reason = error.kind().to_string();
            return StoredCopy::Unreadable { reason };
        }
    };
    if is_newer_form(&text) {
        tracing::warn!(path = %path.display(), "A newer version of Phi wrote the save file");
        return StoredCopy::NewerEnvelope;
    }
    match read_envelope(&text) {
        Ok(save) => StoredCopy::Good(save),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "The save file is damaged");
            StoredCopy::Damaged
        }
    }
}

fn read_text(path: &Path) -> io::Result<Vec<u8>> {
    let mut text = Vec::new();
    // The limit also holds for a file that grows during the read.
    let limit = MAX_FILE_BYTES as u64 + 1;
    File::open(path)?.take(limit).read_to_end(&mut text)?;
    if text.len() > MAX_FILE_BYTES {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    Ok(text)
}

/// The names and the paths of the entries of a folder. A folder that does not exist has none. A
/// name that is not Unicode cannot be a save.
fn entries(folder: &Path) -> Result<Vec<(String, PathBuf)>, io::ErrorKind> {
    let entries = std::fs::read_dir(folder).and_then(|entries| {
        entries
            .map(|entry| entry.map(|entry| (entry.file_name(), entry.path())))
            .collect::<io::Result<Vec<_>>>()
    });
    match entries {
        Ok(entries) => Ok(entries
            .into_iter()
            .filter_map(|(name, path)| Some((name.into_string().ok()?, path)))
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => {
            tracing::error!(path = %folder.display(), %error, "Cannot list the save folder");
            Err(error.kind())
        }
    }
}
