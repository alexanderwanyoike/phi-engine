use std::num::NonZeroU32;

use phi_engine::storage::{LoadedSave, SaveData, SlotId, Storage, StorageTarget, WriteState};
use serde_json::value::RawValue;
use wasm_bindgen::prelude::*;

/// The saves of one game in this page. A test opens them with no game.
#[wasm_bindgen]
pub struct TestStorage {
    storage: Storage,
}

#[wasm_bindgen]
impl TestStorage {
    #[wasm_bindgen(constructor)]
    pub fn new(game: &str) -> Self {
        Self {
            storage: Storage::open(StorageTarget::default(), game),
        }
    }

    /// The JSON text of the data, or the state if there is no data for the game.
    pub fn load(&self, slot: &str) -> Result<String, JsError> {
        Ok(match self.storage.load(&slot_id(slot)?)? {
            LoadedSave::Good(save) => save.data.get().to_owned(),
            LoadedSave::New => "new".to_owned(),
            LoadedSave::Recovered => "recovered".to_owned(),
            LoadedSave::Newer => "newer".to_owned(),
            LoadedSave::Failed { reason } => format!("failed: {reason}"),
        })
    }

    /// Saves the JSON text, and gives the state of the save.
    pub fn save(&mut self, slot: &str, data: String) -> Result<String, JsError> {
        let id = slot_id(slot)?;
        let data = SaveData {
            version: NonZeroU32::MIN,
            data: RawValue::from_string(data)?,
        };
        self.storage.write(id.clone(), data)?;
        let mut slots = self.storage.slots();
        let state = slots.find_map(|(saved, slot)| (*saved == id).then_some(&slot.write));
        Ok(match state {
            Some(WriteState::Saved) => "saved".to_owned(),
            Some(WriteState::Newer) => "newer".to_owned(),
            Some(WriteState::Failed { reason }) => format!("failed: {reason}"),
            Some(WriteState::Idle | WriteState::Saving) | None => "not saved".to_owned(),
        })
    }
}

fn slot_id(slot: &str) -> Result<SlotId, JsError> {
    Ok(SlotId {
        file: "progress".parse()?,
        slot: slot.parse()?,
    })
}
