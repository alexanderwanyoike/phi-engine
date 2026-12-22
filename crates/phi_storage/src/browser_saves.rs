use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use crate::key_store::KeyStore;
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
}

impl BrowserSaves {
    /// The saves, with the slots that they have at the start of the game.
    pub(crate) fn open(
        store: Box<dyn KeyStore>,
        game: &str,
    ) -> Result<(Self, BTreeMap<SlotId, SaveSlot>), ErrorKind> {
        let keys = SaveKeys::new(game);
        let ids: BTreeSet<_> = store
            .keys()?
            .iter()
            .filter_map(|key| keys.slot(key))
            .collect();
        let saves = Self { store, keys };
        let slots = ids.into_iter().map(|id| {
            let slot = saves.read_slot(&id);
            (id, slot)
        });
        let slots = slots.collect();
        Ok((saves, slots))
    }

    pub(crate) fn write(&mut self, job: &WriteJob) -> Result<(), WriteError> {
        self.store
            .set(&self.keys.save(&job.id), &job.text)
            .map_err(|reason| WriteError::Write {
                id: job.id.clone(),
                reason,
            })
    }

    pub(crate) fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        self.store
            .remove(&self.keys.save(id))
            .map_err(|reason| StorageError::Delete {
                id: id.clone(),
                reason,
            })
    }

    fn read_slot(&self, id: &SlotId) -> SaveSlot {
        let key = self.keys.save(id);
        slot(&key, &self.store.get(&key))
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
