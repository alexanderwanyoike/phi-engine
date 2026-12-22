use std::num::NonZeroU32;

use phi_storage::{LoadedSave, SaveSlot, SlotId, SlotState, Storage, StoredCopy, UnseenSaves};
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
    /// The SDK adds the state `upgraded`, which only the game can know.
    state: SlotState,
    /// The data that the game can use.
    #[serde(skip_serializing_if = "Option::is_none")]
    save: Option<WireSaveData<'a>>,
}

#[derive(Debug, Serialize)]
struct WireSaveData<'a> {
    version: NonZeroU32,
    data: &'a str,
}

impl<'a> WireSaveSlot<'a> {
    pub(crate) fn new(
        storage: &'a Storage,
        id: &'a SlotId,
        slot: &'a SaveSlot,
        with_backup: bool,
    ) -> Self {
        let backup = slot.load_backup();
        let has_backup = with_backup
            && matches!(slot.main, StoredCopy::Good(_))
            && !matches!(backup, LoadedSave::Recovered);
        Self {
            id: id.into(),
            save: WireLoadedSave::new(slot.load(), storage.state(id)),
            backup: has_backup.then(|| WireLoadedSave::new(backup, storage.backup_state(id))),
        }
    }
}

impl<'a> WireLoadedSave<'a> {
    fn new(load: LoadedSave<'a>, state: SlotState) -> Self {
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
