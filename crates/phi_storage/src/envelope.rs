use std::num::NonZeroU32;

use phi_json::JsonError;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::save_data::SaveData;

/// The version of the form of a save file, in its field `phi_save`.
const FORM_VERSION: u64 = 1;

/// The file of a save: its data with the version of the form and the version of the data.
#[derive(Deserialize)]
struct Envelope {
    phi_save: ThisForm,
    version: NonZeroU32,
    data: Box<RawValue>,
}

/// A `phi_save` that has the form of this Phi.
#[derive(Deserialize)]
#[serde(try_from = "u64")]
struct ThisForm;

impl TryFrom<u64> for ThisForm {
    type Error = String;

    fn try_from(version: u64) -> Result<Self, Self::Error> {
        if version == FORM_VERSION {
            Ok(Self)
        } else {
            Err(format!("it must be {FORM_VERSION}, and not {version}"))
        }
    }
}

/// The text of the file. The data keeps its text, so a number cannot change.
pub(crate) fn write_envelope(save: &SaveData) -> String {
    format!(
        "{{\n  \"phi_save\": {FORM_VERSION},\n  \"version\": {},\n  \"data\": {}\n}}\n",
        save.version, save.data
    )
}

pub(crate) fn read_envelope(text: &[u8]) -> Result<SaveData, JsonError> {
    let Envelope {
        phi_save: ThisForm,
        version,
        data,
    } = phi_json::parse(text)?;
    Ok(SaveData { version, data })
}

/// True for a file with a form that this Phi does not know. A newer form can have other rules,
/// so this looks at no other field.
pub(crate) fn is_newer_form(text: &[u8]) -> bool {
    #[derive(Deserialize)]
    struct AnyForm {
        phi_save: u64,
    }
    serde_json::from_slice::<AnyForm>(text).is_ok_and(|form| form.phi_save > FORM_VERSION)
}
