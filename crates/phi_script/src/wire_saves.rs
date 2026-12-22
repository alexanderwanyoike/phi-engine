use std::num::NonZeroU32;

use phi_storage::{
    LoadedSave, SaveSlot, SlotId, Storage, StorageError, StoredCopy, UnseenSaves, WriteState,
};
use serde::{Deserialize, Serialize};

/// The `write_save` command. `data` is JSON text.
#[derive(Debug, Deserialize)]
pub struct WriteSaveCommand {
    pub(crate) file: String,
    pub(crate) slot: String,
    pub(crate) version: NonZeroU32,
    pub(crate) data: String,
}

/// The `delete_save` command.
#[derive(Debug, Deserialize)]
pub struct DeleteSaveCommand {
    pub(crate) file: String,
    pub(crate) slot: String,
}

/// The `mark_save_damaged` command. The game cannot use the data that the slot gives.
#[derive(Debug, Deserialize)]
pub struct MarkSaveDamagedCommand {
    pub(crate) file: String,
    pub(crate) slot: String,
    pub(crate) reason: String,
}

/// The `saves` step data.
#[derive(Debug, Serialize)]
pub(crate) struct WireSaves<'a> {
    /// The saves that have a folder, also with no slot.
    pub(crate) files: Vec<&'a str>,
    /// All slots, so that the scripts forget a slot that is not here.
    pub(crate) slots: Vec<WireSlotId<'a>>,
    pub(crate) changed: Vec<WireSaveSlot<'a>>,
    pub(crate) unseen: Vec<WireUnseenSaves>,
}

#[derive(Debug, Serialize)]
pub(crate) struct WireSlotId<'a> {
    file: &'a str,
    slot: &'a str,
}

impl<'a> From<&'a SlotId> for WireSlotId<'a> {
    fn from(id: &'a SlotId) -> Self {
        Self {
            file: id.file.as_str(),
            slot: id.slot.as_str(),
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct WireUnseenSaves {
    file: Option<String>,
    reason: String,
    takes_saves: bool,
}

impl From<UnseenSaves> for WireUnseenSaves {
    fn from(unseen: UnseenSaves) -> Self {
        Self {
            file: unseen.file.map(|file| file.as_str().to_owned()),
            reason: unseen.reason,
            takes_saves: unseen.takes_saves,
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct WireSaveSlot<'a> {
    #[serde(flatten)]
    id: WireSlotId<'a>,
    #[serde(flatten)]
    save: WireLoadedSave<'a>,
    /// What the game gets if it cannot upgrade the save.
    #[serde(skip_serializing_if = "Option::is_none")]
    backup: Option<WireLoadedSave<'a>>,
}

#[derive(Debug, Serialize)]
struct WireLoadedSave<'a> {
    state: WireSaveState,
    /// The data that the game can use.
    #[serde(skip_serializing_if = "Option::is_none")]
    save: Option<WireSaveData<'a>>,
}

#[derive(Debug, Serialize)]
struct WireSaveData<'a> {
    version: NonZeroU32,
    data: &'a str,
}

/// The `SaveState` of the SDK. Only the SDK knows the state `upgraded`.
#[derive(Debug, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum WireSaveState {
    New,
    Loaded,
    Recovered,
    Newer,
    Saving,
    Saved,
    Failed { reason: String },
}

impl<'a> WireSaveSlot<'a> {
    pub(crate) fn new(
        storage: &'a Storage,
        id: &'a SlotId,
        slot: &'a SaveSlot,
        with_backup: bool,
    ) -> Self {
        let mut save = WireLoadedSave::new(slot.load(), || storage.refusal(id));
        if !matches!(slot.main, StoredCopy::Good(_)) {
            return Self {
                id: id.into(),
                save,
                backup: None,
            };
        }
        if let Some(state) = WireSaveState::of_write(&slot.write) {
            save.state = state;
        }
        let backup = slot.load_backup();
        let has_backup = with_backup && !matches!(backup, LoadedSave::Recovered);
        Self {
            id: id.into(),
            save,
            backup: has_backup.then(|| WireLoadedSave::new(backup, || storage.backup_refusal(id))),
        }
    }
}

impl<'a> WireLoadedSave<'a> {
    fn new(load: LoadedSave<'a>, refusal: impl FnOnce() -> Option<StorageError>) -> Self {
        let state = match load {
            LoadedSave::New => WireSaveState::New,
            LoadedSave::Good(_) => WireSaveState::Loaded,
            LoadedSave::Recovered => WireSaveState::Recovered,
            LoadedSave::Newer => WireSaveState::Newer,
            LoadedSave::Failed { reason } => WireSaveState::Failed {
                reason: refusal().map_or_else(|| reason.to_string(), |error| error.to_string()),
            },
        };
        let save = match load {
            LoadedSave::Good(save) => Some(WireSaveData {
                version: save.version,
                data: save.data.get(),
            }),
            _ => None,
        };
        Self { state, save }
    }
}

impl WireSaveState {
    /// The state of the last save of this run, or `None` if this run saved nothing in the slot.
    fn of_write(write: &WriteState) -> Option<Self> {
        match write {
            WriteState::Idle => None,
            WriteState::Saving => Some(Self::Saving),
            WriteState::Saved => Some(Self::Saved),
            WriteState::Newer => Some(Self::Newer),
            WriteState::Failed { reason } => Some(Self::Failed {
                reason: reason.clone(),
            }),
        }
    }
}
