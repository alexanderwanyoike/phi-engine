use std::num::NonZeroU32;

use phi_json::JsonError;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::save_data::SaveData;

/// The file of a save: its data with the version of the form and the version of the data.
#[derive(Deserialize)]
struct Envelope {
    version: NonZeroU32,
    data: Box<RawValue>,
}

/// The text of the file. The data keeps its text, so a number cannot change.
pub(crate) fn write_envelope(save: &SaveData) -> String {
    format!(
        "{{\n  \"phi_save\": 1,\n  \"version\": {},\n  \"data\": {}\n}}\n",
        save.version, save.data
    )
}

pub(crate) fn read_envelope(text: &[u8]) -> Result<SaveData, JsonError> {
    let Envelope { version, data } = phi_json::parse(text)?;
    Ok(SaveData { version, data })
}
