use std::collections::BTreeMap;

use crate::back_end::BackEnd;
use crate::envelope::{read_envelope, write_envelope};
use crate::loaded_save::LoadedSave;
use crate::save_data::SaveData;
use crate::save_folders::SaveFolders;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::storage_target::StorageTarget;
use crate::stored_copy::StoredCopy;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The save slots of one game.
///
/// A thread writes the files. `poll` gives its results to the slots, and `finish` waits for
/// all writes. A store that goes away with no `finish` can lose the saves that wait.
#[derive(Debug)]
pub struct Storage {
    back_end: BackEnd,
    slots: BTreeMap<SlotId, SaveSlot>,
    folders: SaveFolders,
    /// The main copies that the game could not use. The files still have them.
    refused: BTreeMap<SlotId, SaveData>,
}

impl Storage {
    /// Reads all slots of the game, so that a script gets its data with no wait.
    pub fn open(target: StorageTarget, game: &str) -> Self {
        let (back_end, slots, folders) = BackEnd::open(target, game);
        for (id, slot) in &slots {
            let uses_backup = !matches!(slot.main, StoredCopy::Good(_))
                && matches!(slot.load(), LoadedSave::Good(_));
            if uses_backup {
                tracing::warn!(file = %id, "The game uses the backup of this save");
            }
        }
        Self {
            back_end,
            slots,
            folders,
            refused: BTreeMap::new(),
        }
    }

    /// The slots that have data, in the order of their names.
    pub fn slots(&self) -> impl Iterator<Item = (&SlotId, &SaveSlot)> {
        self.slots.iter()
    }

    /// What the game gets from a slot, also from a slot with no data. A name that differs from
    /// an existing name only in case is an error, so the game does not take the save as new.
    pub fn load(&self, id: &SlotId) -> Result<LoadedSave<'_>, StorageError> {
        self.check_name_case(id)?;
        Ok(match self.folders.reason(id) {
            Some(reason) => LoadedSave::Failed { reason },
            None => self.slots.get(id).map_or(LoadedSave::New, SaveSlot::load),
        })
    }

    /// Replaces the data of a slot in memory at once and starts the write of its file. The
    /// `write` of the slot gives the result. An error changes nothing.
    pub fn write(&mut self, id: SlotId, data: SaveData) -> Result<(), StorageError> {
        self.folders.check(&id)?;
        self.check_replace(&id, &data)?;
        let size = data.data.get().len();
        if size > SaveData::MAX_BYTES {
            return Err(StorageError::TooLarge { id, size });
        }
        let text = write_envelope(&data);
        // A `RawValue` accepts text that the checked parse refuses at the next start, such as
        // half of an emoji.
        if let Err(source) = read_envelope(text.as_bytes()) {
            return Err(StorageError::Json { id, source });
        }
        // The folder can stay on the disk also after a write that fails.
        self.folders.saves.entry(id.file.clone()).or_default();
        let write = self.back_end.write(WriteJob {
            id: id.clone(),
            version: data.version,
            text,
            refused: self.refused.get(&id).cloned(),
        });
        let slot = self.slots.entry(id).or_default();
        slot.main = StoredCopy::Good(data);
        slot.write = write;
        Ok(())
    }

    /// Removes the data of a slot, also data that this game cannot use. The damaged copies
    /// stay. It waits for a write of this slot that is in progress. After an error the slot has
    /// its data, but the backup file can be gone. A save that waited is then saved.
    ///
    /// The game stops during this call. That is short, unless a different program has the files
    /// open on Windows. The attempts then take at most about 4 seconds, which is 2 seconds for
    /// the write in progress and 1 second for each of the two files. A write of a different slot
    /// that started before can add its own time.
    pub fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        self.folders.check(id)?;
        self.check_name_case(id)?;
        let (progress, waiting) = self.back_end.stop_slot(id);
        self.show(progress);
        if let Err(error) = self.back_end.delete(id) {
            if let Some(job) = waiting {
                let state = self.back_end.write(job);
                self.show(vec![(id.clone(), state)]);
            }
            return Err(error);
        }
        self.slots.remove(id);
        self.refused.remove(id);
        Ok(())
    }

    /// Tells the store that the game cannot use the copy that `load` gives, such as after an
    /// upgrade that failed. The files stay as they are until the next save.
    pub fn mark_damaged(&mut self, id: &SlotId) {
        let Some(slot) = self.slots.get_mut(id) else {
            return;
        };
        if let StoredCopy::Good(main) = &slot.main {
            self.refused.insert(id.clone(), main.clone());
            slot.main = StoredCopy::Damaged;
        } else if let StoredCopy::Good(_) = slot.backup {
            slot.backup = StoredCopy::Damaged;
        }
    }

    /// Gives the results of the writer to the slots, with no wait.
    pub fn poll(&mut self) {
        let progress = self.back_end.poll();
        self.show(progress);
    }

    /// Waits until each write has ended.
    pub fn finish(&mut self) {
        let progress = self.back_end.finish();
        self.show(progress);
    }

    fn show(&mut self, progress: Vec<(SlotId, WriteState)>) {
        for (id, state) in progress {
            if state == WriteState::Saved {
                self.refused.remove(&id);
            }
            if let Some(slot) = self.slots.get_mut(&id) {
                slot.write = state;
            }
        }
    }

    /// Refuses a slot whose files can be the files of a different slot on Windows and macOS.
    fn check_name_case(&self, id: &SlotId) -> Result<(), StorageError> {
        // Two saves have two folders, so only the slots of one save can have a conflict.
        let slots = self.slots.keys().filter(|other| other.file == id.file);
        let slots = slots.map(|other| &other.slot);

        id.file.check_case(self.folders.saves.keys())?;
        id.slot.check_case(slots)
    }

    /// A save must not replace data that nobody can use now, or a slot with a different name.
    fn check_replace(&self, id: &SlotId, data: &SaveData) -> Result<(), StorageError> {
        let id = id.clone();
        match self.load(&id)? {
            LoadedSave::Good(stored) if data.version < stored.version => {
                Err(StorageError::OlderVersion {
                    id,
                    version: data.version,
                    stored: stored.version,
                })
            }
            LoadedSave::Newer => Err(StorageError::NewerEnvelope(id)),
            LoadedSave::Failed { reason } => Err(StorageError::Unreadable { id, reason }),
            LoadedSave::Good(_) | LoadedSave::New | LoadedSave::Recovered => Ok(()),
        }
    }
}
