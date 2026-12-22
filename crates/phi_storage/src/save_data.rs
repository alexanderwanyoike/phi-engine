use std::num::NonZeroU32;

use serde_json::value::RawValue;

/// The data of one save, with the version that the game gave it.
#[derive(Debug, Clone)]
pub struct SaveData {
    pub version: NonZeroU32,
    /// The JSON text of the game, which Rust does not change.
    pub data: Box<RawValue>,
}

impl SaveData {
    /// The largest JSON text of one slot.
    pub const MAX_BYTES: usize = 1024 * 1024;
}
