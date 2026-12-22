use std::collections::BTreeMap;

use crate::back_end::BackEnd;
use crate::envelope::{read_envelope, write_envelope};
use crate::save_data::SaveData;
use crate::save_slot::SaveSlot;
use crate::slot_id::SlotId;
use crate::storage_error::StorageError;
use crate::storage_target::StorageTarget;
use crate::stored_copy::StoredCopy;
use crate::unlisted_folders::UnlistedFolders;

/// The save slots of one game.
#[derive(Debug)]
pub struct Storage {
    back_end: BackEnd,
    slots: BTreeMap<SlotId, SaveSlot>,
    unlisted: UnlistedFolders,
}

impl Storage {
    /// Reads all slots of the game, so that a script gets its data with no wait.
    pub fn open(target: StorageTarget, game: &str) -> Self {
        let back_end = BackEnd::new(target, game);
        let (slots, unlisted) = back_end.read_slots();
        Self {
            back_end,
            slots,
            unlisted,
        }
    }

    /// The slots that have data, in the order of their names.
    pub fn slots(&self) -> impl Iterator<Item = (&SlotId, &SaveSlot)> {
        self.slots.iter()
    }

    /// Replaces the data of a slot. An error changes nothing.
    pub fn write(&mut self, id: SlotId, data: SaveData) -> Result<(), StorageError> {
        self.unlisted.check(&id)?;
        self.check_name_case(&id)?;
        self.check_stored_copy(&id, &data)?;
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
        if let Err(reason) = self.back_end.write(&id, &text) {
            return Err(StorageError::Write { id, reason });
        }
        let main = StoredCopy::Good(data);
        self.slots.insert(id, SaveSlot { main });
        Ok(())
    }

    /// Removes the data of a slot, also data that this game cannot use. An error changes
    /// nothing.
    pub fn delete(&mut self, id: &SlotId) -> Result<(), StorageError> {
        self.unlisted.check(id)?;
        if let Err(reason) = self.back_end.delete(id) {
            let id = id.clone();
            return Err(StorageError::Delete { id, reason });
        }
        self.slots.remove(id);
        Ok(())
    }

    fn check_name_case(&self, id: &SlotId) -> Result<(), StorageError> {
        let conflict = self.slots.keys().find_map(|other| {
            // Two saves have two folders, so only the slots of one save can have a conflict.
            let (name, existing) = if id.file == other.file {
                (&id.slot, &other.slot)
            } else {
                (&id.file, &other.file)
            };
            name.differs_only_in_case(existing)
                .then_some((name, existing))
        });
        match conflict {
            Some((name, existing)) => Err(StorageError::NameCase {
                name: name.clone(),
                existing: existing.clone(),
            }),
            None => Ok(()),
        }
    }

    /// A save must not replace data that this game cannot use.
    fn check_stored_copy(&self, id: &SlotId, data: &SaveData) -> Result<(), StorageError> {
        let id = id.clone();
        match self.slots.get(&id).map(|slot| &slot.main) {
            Some(StoredCopy::Good(stored)) if data.version < stored.version => {
                Err(StorageError::OlderVersion {
                    id,
                    version: data.version,
                    stored: stored.version,
                })
            }
            None | Some(StoredCopy::Good(_)) => Ok(()),
            Some(StoredCopy::Damaged) => Err(StorageError::Damaged(id)),
            Some(StoredCopy::NewerEnvelope) => Err(StorageError::NewerEnvelope(id)),
            Some(StoredCopy::Unreadable { reason }) => Err(StorageError::Unreadable {
                id,
                reason: reason.clone(),
            }),
        }
    }
}
