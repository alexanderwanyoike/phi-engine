use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use crate::key_store::KeyStore;
use crate::loaded_save::LoadedSave;
use crate::save_keys::SaveKeys;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::stored_copy::StoredCopy;
use crate::write_error::WriteError;
use crate::write_job::WriteJob;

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
    /// The saves, with the slots that they have at the start of the game.
    pub(crate) fn open(
        store: Box<dyn KeyStore>,
        game: &str,
    ) -> Result<(Self, BTreeMap<SlotId, SaveSlot>), ErrorKind> {
        let keys = SaveKeys::new(game);
        let known = store.keys()?;
        let known = known.iter().filter_map(|key| keys.slot(key)).collect();
        let saves = Self { store, keys, known };
        let slots = saves.known.iter();
        let slots = slots.map(|id| (id.clone(), saves.read_slot(id))).collect();
        Ok((saves, slots))
    }

    /// Replaces the save of a slot. It reads the value again, because a different tab can write
    /// it while this game runs.
    pub(crate) fn write(&mut self, job: &WriteJob) -> Result<(), WriteError> {
        let id = &job.id;
        let key = self.keys.save(id);
        let old_text = self.store.get(&key);
        let old_save = job.check_old_save(slot(&key, &old_text), self.known.contains(id))?;
        let damaged_copy = match (old_save.main, old_text) {
            (StoredCopy::Damaged, Ok(Some(text))) => Some(self.keep_damaged(id, &text)?),
            _ => None,
        };
        if let Err(reason) = self.store.set(&key, &job.text) {
            // The damaged value is still in its place. Without this, each later attempt leaves
            // one more copy.
            if let Some(copy) = damaged_copy {
                if let Err(reason) = self.store.remove(&copy) {
                    tracing::warn!(key = copy, %reason, "Cannot delete the copy of the damaged save");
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

    pub(crate) fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        let is_empty = || matches!(self.read_slot(id).load(), LoadedSave::New);
        if !self.known.contains(id) && !is_empty() {
            return Err(StorageError::Unknown(id.clone()));
        }
        self.store
            .remove(&self.keys.save(id))
            .map_err(|reason| StorageError::Delete {
                id: id.clone(),
                reason,
            })?;
        self.known.remove(id);
        Ok(())
    }

    fn read_slot(&self, id: &SlotId) -> SaveSlot {
        let key = self.keys.save(id);
        slot(&key, &self.store.get(&key))
    }

    /// Copies a damaged save to the first free key, and gives the key.
    fn keep_damaged(&self, id: &SlotId, text: &str) -> Result<String, WriteError> {
        let copied = self.free_key(id).and_then(|key| {
            self.store.set(&key, text)?;
            Ok(key)
        });
        copied.map_err(|reason| WriteError::KeepDamaged {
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
