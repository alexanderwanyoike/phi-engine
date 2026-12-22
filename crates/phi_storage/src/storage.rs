use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use std::sync::Arc;

use crate::back_end::BackEnd;
#[cfg(target_arch = "wasm32")]
use crate::browser_saves::BrowserSaves;
use crate::envelope::{read_envelope, write_envelope};
use crate::file_end::FileEnd;
#[cfg(not(target_arch = "wasm32"))]
use crate::file_saves::FileSaves;
#[cfg(not(target_arch = "wasm32"))]
use crate::game_folder::game_folder;
use crate::loaded_save::LoadedSave;
use crate::memory_saves::MemorySaves;
#[cfg(not(target_arch = "wasm32"))]
use crate::no_folder_saves::NoFolderSaves;
use crate::opened_saves::OpenedSaves;
use crate::page_reason;
#[cfg(target_arch = "wasm32")]
use crate::page_store::PageStore;
use crate::save_data::SaveData;
use crate::save_folders::SaveFolders;
use crate::save_name::SaveName;
use crate::save_slot::SaveSlot;
use crate::settings_error::SettingsError;
use crate::settings_fault::SettingsFault;
#[cfg(not(target_arch = "wasm32"))]
use crate::settings_folder::SettingsFolder;
use crate::settings_job::{SettingsCheck, SettingsJob};
use crate::settings_state::SettingsState;
#[cfg(not(target_arch = "wasm32"))]
use crate::side_file::SideFile;
use crate::slot_id::SlotId;
use crate::slot_state::SlotState;
use crate::storage_error::StorageError;
use crate::storage_target::StorageTarget;
use crate::stored_copy::StoredCopy;
use crate::stored_settings::StoredSettings;
use crate::unseen_saves::UnseenSaves;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The save slots and the settings of one game.
///
/// A thread writes the files. `poll` gives its results to the slots, and `finish` waits for
/// all writes. A store that goes away with no `finish` can lose the saves that wait. In a page,
/// each write ends at once.
#[derive(Debug)]
pub struct Storage {
    back_end: Box<dyn BackEnd>,
    slots: BTreeMap<SlotId, SaveSlot>,
    revision: u64,
    folders: SaveFolders,
    /// The saves that the game could not use and that a file can have. A slot can have more
    /// than one, because a mark can come during a write, and that write can fail.
    refused: BTreeMap<SlotId, Vec<Arc<SaveData>>>,
    settings: StoredSettings,
    settings_write: WriteState,
    /// `None` for a store that has no files.
    #[cfg(not(target_arch = "wasm32"))]
    settings_folder: Option<PathBuf>,
}

impl Default for Storage {
    /// A store in memory, so only a caller that asks for it uses the files of the player.
    fn default() -> Self {
        Self::with_saves(OpenedSaves::empty(MemorySaves))
    }
}

impl Storage {
    /// Reads the settings and all slots of the game, so that a script gets its data with no wait.
    pub fn open(target: StorageTarget, game: &str) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let settings_folder = target.settings_folder(game);
        let saves = match target {
            StorageTarget::Memory => OpenedSaves::empty(MemorySaves),
            #[cfg(not(target_arch = "wasm32"))]
            StorageTarget::Folders { config, data } => FileSaves::open(
                &game_folder(&data, game),
                SettingsFolder::new(game_folder(&config, game)),
            ),
            #[cfg(not(target_arch = "wasm32"))]
            StorageTarget::GameFolder { path } => {
                FileSaves::open(&path, SettingsFolder::new(path.clone()))
            }
            #[cfg(not(target_arch = "wasm32"))]
            StorageTarget::NoUserFolder => OpenedSaves::empty(NoFolderSaves),
            #[cfg(target_arch = "wasm32")]
            StorageTarget::Browser => BrowserSaves::open(Box::new(PageStore), game),
        };
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            settings_folder,
            ..Self::with_saves(saves)
        }
    }

    pub(crate) fn with_saves(saves: OpenedSaves) -> Self {
        let OpenedSaves {
            back_end,
            mut slots,
            folders,
            settings,
        } = saves;
        let revision = 1;
        for (id, slot) in &mut slots {
            slot.revision = revision;
            let uses_backup = !matches!(slot.main, StoredCopy::Good(_))
                && matches!(slot.load(), LoadedSave::Good(_));
            if uses_backup {
                tracing::warn!(file = %id, "The game uses the backup of this save");
            }
        }
        Self {
            back_end,
            slots,
            revision,
            folders,
            refused: BTreeMap::new(),
            settings,
            settings_write: WriteState::Idle,
            #[cfg(not(target_arch = "wasm32"))]
            settings_folder: None,
        }
    }

    /// The slots that have data, in the order of their names.
    pub fn slots(&self) -> impl Iterator<Item = (&SlotId, &SaveSlot)> {
        self.slots.iter()
    }

    /// The saves that have a folder, also with no slot. A new name must not differ from one of
    /// them only in case.
    pub fn files(&self) -> impl Iterator<Item = &SaveName> {
        self.folders.saves.keys()
    }

    /// Goes up with each change of a slot, also when a slot goes away. It is never 0.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The slots that changed after this revision. After 0, these are all slots.
    pub fn changed_since(&self, revision: u64) -> impl Iterator<Item = (&SlotId, &SaveSlot)> {
        self.slots()
            .filter(move |(_, slot)| slot.revision > revision)
    }

    /// What the game gets from a slot, also from a slot with no data. A name that differs from
    /// an existing name only in case is an error, so the game does not take the save as new.
    pub fn load(&self, id: &SlotId) -> Result<LoadedSave<'_>, StorageError> {
        self.check_name_case(id)?;
        Ok(match self.folders.reason(id) {
            Some(reason) => LoadedSave::Failed { reason },
            None => match self.slots.get(id) {
                Some(slot) => slot.load(),
                None => self.back_end.load_missing(),
            },
        })
    }

    /// The saves that the store could not look for at its start. A slot of them that `slots` does
    /// not give can have data.
    pub fn unseen(&self) -> Vec<UnseenSaves> {
        let mut unseen = self.folders.unseen();
        if let LoadedSave::Failed { reason } = self.back_end.load_missing() {
            unseen.push(UnseenSaves {
                file: None,
                reason: page_reason::blocked(reason),
                takes_saves: true,
            });
        }
        unseen
    }

    /// The state of the last save, or of the load if this run saved nothing in the slot.
    pub fn state(&self, id: &SlotId) -> SlotState {
        if let Err(error) = self.folders.check(id) {
            let reason = error.to_string();
            return SlotState::Failed { reason };
        }
        let Some(slot) = self.slots.get(id) else {
            return match self.back_end.load_missing() {
                LoadedSave::Failed { reason } => SlotState::Failed {
                    reason: page_reason::blocked(reason),
                },
                _ => SlotState::New,
            };
        };
        match (&slot.main, &slot.write) {
            (StoredCopy::Good(_), WriteState::Saving) => SlotState::Saving,
            (StoredCopy::Good(_), WriteState::Saved) => SlotState::Saved,
            (StoredCopy::Good(_), WriteState::Newer) => SlotState::Newer,
            (StoredCopy::Good(_), WriteState::Failed { reason }) => SlotState::Failed {
                reason: reason.clone(),
            },
            _ => self.load_state(id, slot, slot.load()),
        }
    }

    /// The state that the slot would have if the game could not use its main copy.
    pub fn backup_state(&self, id: &SlotId) -> SlotState {
        self.slots.get(id).map_or(SlotState::New, |slot| {
            self.load_state(id, slot, slot.load_backup())
        })
    }

    fn load_state(&self, id: &SlotId, slot: &SaveSlot, load: LoadedSave<'_>) -> SlotState {
        match load {
            LoadedSave::New => SlotState::New,
            LoadedSave::Good(_) => SlotState::Loaded,
            LoadedSave::Recovered => SlotState::Recovered,
            LoadedSave::Newer => SlotState::Newer,
            LoadedSave::Failed { reason } => SlotState::Failed {
                reason: self
                    .back_end
                    .unreadable(id.clone(), slot, reason)
                    .to_string(),
            },
        }
    }

    /// Why the slot takes no save, because it has data that this version of Phi cannot use now.
    pub(crate) fn refusal(&self, id: &SlotId) -> Option<StorageError> {
        let slot = self.slots.get(id)?;
        match slot.load() {
            LoadedSave::Newer => Some(StorageError::NewerEnvelope(id.clone())),
            LoadedSave::Failed { reason } => {
                Some(self.back_end.unreadable(id.clone(), slot, reason))
            }
            LoadedSave::Good(_) | LoadedSave::New | LoadedSave::Recovered => None,
        }
    }

    /// Replaces the data of a slot in memory at once and starts the write of its file. The
    /// `write` of the slot gives the result. An error changes nothing.
    pub fn write(&mut self, id: SlotId, data: SaveData) -> Result<(), StorageError> {
        self.folders.check(&id)?;
        self.check_name_case(&id)?;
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
            refused: self.refused.get(&id).cloned().unwrap_or_default(),
        });
        if write == WriteState::Saved {
            // The save is in its place already, so no refused save is there.
            self.refused.remove(&id);
        }
        let slot = self.slots.entry(id).or_default();
        slot.main = StoredCopy::Good(data);
        slot.write = write;
        self.revision += 1;
        slot.revision = self.revision;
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
                if let Some(slot) = self.slots.get_mut(id) {
                    slot.write = state;
                    self.revision += 1;
                    slot.revision = self.revision;
                }
            }
            return Err(error);
        }
        self.slots.remove(id);
        self.refused.remove(id);
        self.revision += 1;
        Ok(())
    }

    /// Tells the store that the game cannot use the copy that `load` gives, such as after an
    /// upgrade that failed. The files stay as they are until the next save.
    pub fn mark_damaged(&mut self, id: &SlotId) {
        let Some(slot) = self.slots.get_mut(id) else {
            return;
        };
        let copy = match &slot.main {
            StoredCopy::Good(_) => &mut slot.main,
            _ => &mut slot.backup,
        };
        if let StoredCopy::Good(save) = copy {
            let refused = self.refused.entry(id.clone()).or_default();
            refused.push(Arc::new(save.clone()));
            *copy = StoredCopy::Damaged;
        }
        self.revision += 1;
        slot.revision = self.revision;
    }

    /// The saved settings at the start of the game. It gives `None` with no settings, and for
    /// settings that the game cannot use. Those stay as they are until the first save.
    pub fn load_settings<T>(
        &self,
        parse: impl FnOnce(&[u8]) -> Result<T, SettingsFault>,
    ) -> Option<T> {
        let StoredSettings::Text { text, place } = &self.settings else {
            return None;
        };
        match parse(text) {
            Ok(settings) => {
                tracing::info!(place, "The game uses the saved settings of the player");
                Some(settings)
            }
            Err(SettingsFault::Newer) => {
                tracing::warn!(
                    place,
                    "A newer version of the game wrote the saved settings, so the game does not \
                     use them"
                );
                None
            }
            Err(SettingsFault::Damaged { reason }) => {
                tracing::warn!(
                    place,
                    reason,
                    "The saved settings are damaged, so the game does not use them"
                );
                None
            }
        }
    }

    /// Starts the write of the settings. `settings_state` gives the result, and also each
    /// error of this call.
    pub fn write_settings(
        &mut self,
        text: String,
        check: SettingsCheck,
    ) -> Result<(), SettingsError> {
        self.check_settings(&text, check).inspect_err(|error| {
            let reason = error.to_string();
            self.settings_write = WriteState::Failed { reason };
        })?;
        let start_fault = match &self.settings {
            StoredSettings::Text { text, .. } => check(text).err(),
            _ => None,
        };
        self.settings_write = self.back_end.write_settings(SettingsJob {
            text,
            check,
            start_fault,
        });
        Ok(())
    }

    /// The file with this name next to the settings file. A store with no files has none.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn side_file(&self, name: &str) -> Option<SideFile> {
        let folder = self.settings_folder.as_ref()?;
        Some(SideFile::new(folder.join(name)))
    }

    /// The state of the last save of the settings.
    pub fn settings_state(&self) -> SettingsState {
        (&self.settings_write).into()
    }

    fn check_settings(&self, text: &str, check: SettingsCheck) -> Result<(), SettingsError> {
        if let StoredSettings::Unreadable { reason } = self.settings {
            return Err(self.back_end.unreadable_settings(reason));
        }
        check(text.as_bytes()).map_err(|fault| {
            SettingsError::Text(match fault {
                SettingsFault::Newer => "the new text has a newer version".to_owned(),
                SettingsFault::Damaged { reason } => reason,
            })
        })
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

    fn show(&mut self, progress: Vec<FileEnd>) {
        for end in progress {
            let end = match end {
                FileEnd::Save(end) => end,
                FileEnd::Settings(state) => {
                    self.settings_write = state;
                    continue;
                }
            };
            if let Some(refused) = self.refused.get_mut(&end.id) {
                end.remove_replaced(refused);
            }
            if let Some(slot) = self.slots.get_mut(&end.id) {
                slot.write = end.state;
                if let Some(backup) = end.backup {
                    slot.backup = backup;
                }
                self.revision += 1;
                slot.revision = self.revision;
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

    /// A save must not replace data that nobody can use now.
    fn check_replace(&self, id: &SlotId, data: &SaveData) -> Result<(), StorageError> {
        if let Some(refusal) = self.refusal(id) {
            return Err(refusal);
        }
        match self.slots.get(id).map(SaveSlot::load) {
            Some(LoadedSave::Good(stored)) if data.version < stored.version => {
                Err(StorageError::OlderVersion {
                    id: id.clone(),
                    version: data.version,
                    stored: stored.version,
                })
            }
            _ => Ok(()),
        }
    }
}
