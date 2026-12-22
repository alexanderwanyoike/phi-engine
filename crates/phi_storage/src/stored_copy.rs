use std::fmt;
use std::io::ErrorKind;

use crate::envelope::{is_newer_form, read_envelope};
use crate::save_data::SaveData;

/// What a copy of a save on the disk was at the start of the game.
#[derive(Debug, Clone, Default)]
pub enum StoredCopy {
    #[default]
    Absent,
    Good(SaveData),
    /// The text is not a save.
    Damaged,
    /// A newer Phi wrote the file in a form that this Phi does not know.
    NewerEnvelope,
    /// Nobody saw the data, because the system did not let Phi read it or it is too large.
    Unreadable {
        reason: ErrorKind,
    },
}

impl StoredCopy {
    /// The copy with this text. `place` is only for the log, because it can have the name of
    /// the user.
    pub(crate) fn from_text(text: &[u8], place: impl fmt::Display) -> Self {
        if text.len() > SaveData::MAX_FILE_BYTES {
            let reason = ErrorKind::FileTooLarge;
            tracing::warn!(%place, %reason, "Cannot read the save");
            return Self::Unreadable { reason };
        }
        if is_newer_form(text) {
            tracing::warn!(%place, "A newer version of Phi wrote the save");
            return Self::NewerEnvelope;
        }
        match read_envelope(text) {
            Ok(save) => Self::Good(save),
            Err(error) => {
                tracing::warn!(%place, %error, "The save is damaged");
                Self::Damaged
            }
        }
    }
}
