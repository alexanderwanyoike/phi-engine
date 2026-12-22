use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use crate::back_end::BackEnd;
use crate::blocked_saves::BlockedSaves;
use crate::key_store::KeyStore;
use crate::loaded_save::LoadedSave;
use crate::opened_saves::OpenedSaves;
use crate::save_folders::SaveFolders;
use crate::save_keys::SaveKeys;
use crate::save_slot::SaveSlot;
use crate::settings_error::SettingsError;
use crate::settings_job::SettingsJob;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::stored_copy::StoredCopy;
use crate::stored_settings::StoredSettings;
use crate::write_end::WriteEnd;
use crate::write_error::WriteError;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The saves of one game in the storage of a page. A page replaces a value at once, and
/// completely or not at all. So a save needs no backup and no writer thread.
#[derive(Debug)]
pub(crate) struct BrowserSaves {
    store: Box<dyn KeyStore>,
    keys: SaveKeys,
    /// The slots that the store read or wrote. A different tab can write a different slot, and
    /// nothing must replace that save.
    known: BTreeSet<SlotId>,
}

impl BrowserSaves {
    pub(crate) fn open(store: Box<dyn KeyStore>, game: &str) -> OpenedSaves {
        let keys = SaveKeys::new(game);
        let all_keys = match store.keys() {
            Ok(all_keys) => all_keys,
            Err(reason) => {
                tracing::warn!(%reason, "The browser blocks the storage of this page");
                return OpenedSaves::empty(BlockedSaves { reason });
            }
        };
        let known = all_keys.iter().filter_map(|key| keys.slot(key)).collect();
        let saves = Self { store, keys, known };
        let slots = saves.known.iter();
        let slots: BTreeMap<_, _> = slots.map(|id| (id.clone(), saves.read_slot(id))).collect();
        let mut folders = SaveFolders::default();
        let names = slots.keys().map(|id| (id.file.clone(), None));
        folders.saves.extend(names);
        OpenedSaves {
            back_end: Box::new(saves),
            slots,
            folders,
            settings: StoredSettings::Absent,
        }
    }

    /// Replaces the save of a slot. It reads the value again, because a different tab can write
    /// it while this game runs.
    fn replace(&mut self, job: &WriteJob) -> Result<(), WriteError> {
        let id = &job.id;
        let key = self.keys.save(id);
        let old_text = self.store.get(&key);
        let old_save = job.check_old_save(slot(&key, &old_text), self.known.contains(id))?;
        // After a failed write, the value can be a good save and the refused data only in memory.
        // The game did not get that save again, and a page has no backup, so it gets a copy too.
        let needs_copy = matches!(old_save.main, StoredCopy::Damaged) || !job.refused.is_empty();
        let old_copy = match old_text {
            Ok(Some(text)) if needs_copy => Some(self.keep_copy(id, &text)?),
            _ => None,
        };
        if let Err(reason) = self.store.set(&key, &job.text) {
            // The old value is still in its place. Without this, each later attempt leaves one
            // more copy.
            if let Some(copy) = old_copy {
                if let Err(reason) = self.store.remove(&copy) {
                    tracing::warn!(key = copy, %reason, "Cannot delete the copy of the old save");
                }
            }
            return Err(WriteError::Write {
                id: id.clone(),
                reason,
            });
        }
        self.known.insert(id.clone());
        Ok(())
    }

    fn read_slot(&self, id: &SlotId) -> SaveSlot {
        let key = self.keys.save(id);
        slot(&key, &self.store.get(&key))
    }

    /// Copies a save that the new save replaces to the first free key, and gives the key.
    fn keep_copy(&self, id: &SlotId, text: &str) -> Result<String, WriteError> {
        let copied = self.free_key(id).and_then(|key| {
            self.store.set(&key, text)?;
            Ok(key)
        });
        copied.map_err(|reason| WriteError::KeepOld {
            id: id.clone(),
            reason,
        })
    }

    fn free_key(&self, id: &SlotId) -> Result<String, ErrorKind> {
        let mut number = 1;
        loop {
            let key = self.keys.damaged(id, number);
            if self.store.get(&key)?.is_none() {
                return Ok(key);
            }
            number += 1;
        }
    }
}

impl BackEnd for BrowserSaves {
    fn write(&mut self, job: WriteJob) -> WriteState {
        match self.replace(&job) {
            Ok(()) => WriteState::Saved,
            Err(error) => WriteEnd::failed(job.id, page_error(error), None).state,
        }
    }

    fn write_settings(&mut self, _job: SettingsJob) -> WriteState {
        SettingsError::Browser.into()
    }

    fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        let is_empty = || matches!(self.read_slot(id).load(), LoadedSave::New);
        if !self.known.contains(id) && !is_empty() {
            return Err(StorageError::Unknown(id.clone()));
        }
        self.store.remove(&self.keys.save(id)).map_err(|reason| {
            let id = id.clone();
            match reason {
                ErrorKind::PermissionDenied => StorageError::Blocked { id, reason },
                _ => StorageError::Delete { id, reason },
            }
        })?;
        self.known.remove(id);
        Ok(())
    }

    fn unreadable(&self, id: SlotId, _slot: &SaveSlot, reason: ErrorKind) -> StorageError {
        match reason {
            ErrorKind::PermissionDenied => StorageError::Blocked { id, reason },
            _ => StorageError::UnreadableValue { id, reason },
        }
    }
}

/// Gives an error the words for a page. The browser can block the storage at any time.
fn page_error(error: WriteError) -> WriteError {
    match error {
        WriteError::Read { id, reason }
        | WriteError::KeepOld { id, reason }
        | WriteError::Write { id, reason }
            if reason == ErrorKind::PermissionDenied =>
        {
            WriteError::Blocked { id, reason }
        }
        WriteError::Read { id, reason } => WriteError::ReadValue { id, reason },
        error => error,
    }
}

/// The slot with this value of a key. A page has no backup of it.
fn slot(key: &str, text: &Result<Option<String>, ErrorKind>) -> SaveSlot {
    let main = match text {
        Ok(Some(text)) => StoredCopy::from_text(text.as_bytes(), key),
        Ok(None) => StoredCopy::Absent,
        Err(reason) => StoredCopy::Unreadable { reason: *reason },
    };
    SaveSlot {
        main,
        ..SaveSlot::default()
    }
}

#[cfg(test)]
mod tests;
