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
    /// The copy with this text, with no log. A store that reads a copy again uses it, so that a
    /// fault gives one line in the log.
    pub(crate) fn from_text(text: &[u8]) -> Self {
        Self::read(text, |_| {})
    }

    /// The copy with this text, and a warning if Phi cannot use it. `place` is only for the log,
    /// because it can have the name of the user.
    pub(crate) fn from_text_with_log(text: &[u8], place: impl fmt::Display) -> Self {
        Self::read(text, |fault| match fault {
            Fault::Unreadable(reason) => tracing::warn!(%place, %reason, "Cannot read the save"),
            Fault::Newer => tracing::warn!(%place, "A newer version of Phi wrote the save"),
            Fault::Damaged(error) => tracing::warn!(%place, %error, "The save is damaged"),
        })
    }

    fn read(text: &[u8], on_fault: impl FnOnce(Fault<'_>)) -> Self {
        if text.len() > SaveData::MAX_FILE_BYTES {
            let reason = ErrorKind::FileTooLarge;
            on_fault(Fault::Unreadable(reason));
            return Self::Unreadable { reason };
        }
        if is_newer_form(text) {
            on_fault(Fault::Newer);
            return Self::NewerEnvelope;
        }
        match read_envelope(text) {
            Ok(save) => Self::Good(save),
            Err(error) => {
                on_fault(Fault::Damaged(&error));
                Self::Damaged
            }
        }
    }
}

/// Why Phi cannot use the text of a copy.
enum Fault<'a> {
    Unreadable(ErrorKind),
    Newer,
    Damaged(&'a dyn fmt::Display),
}
