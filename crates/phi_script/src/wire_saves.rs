use std::num::NonZeroU32;

use phi_storage::{LoadedSave, SaveSlot, SlotId, Storage, UnseenSaves, WriteState};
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

/// The `SaveState` of the SDK.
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
    pub(crate) fn new(storage: &'a Storage, id: &'a SlotId, slot: &'a SaveSlot) -> Self {
        let load = slot.load();
        Self {
            id: id.into(),
            state: WireSaveState::new(storage, id, load, &slot.write),
            save: match load {
                LoadedSave::Good(save) => Some(WireSaveData {
                    version: save.version,
                    data: save.data.get(),
                }),
                _ => None,
            },
        }
    }
}

impl WireSaveState {
    /// The state of the last save, or of the load if this run saved nothing in the slot.
    fn new(storage: &Storage, id: &SlotId, load: LoadedSave<'_>, write: &WriteState) -> Self {
        match (write, load) {
            (WriteState::Saving, _) => Self::Saving,
            (WriteState::Saved, _) => Self::Saved,
            (WriteState::Newer, _) | (WriteState::Idle, LoadedSave::Newer) => Self::Newer,
            (WriteState::Failed { reason }, _) => Self::Failed {
                reason: reason.clone(),
            },
            (WriteState::Idle, LoadedSave::New) => Self::New,
            (WriteState::Idle, LoadedSave::Good(_)) => Self::Loaded,
            (WriteState::Idle, LoadedSave::Recovered) => Self::Recovered,
            (WriteState::Idle, LoadedSave::Failed { reason }) => Self::Failed {
                reason: storage
                    .refusal(id)
                    .map_or_else(|| reason.to_string(), |refusal| refusal.to_string()),
            },
        }
    }
}
