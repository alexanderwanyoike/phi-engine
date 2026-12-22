use std::io::ErrorKind;

use thiserror::Error;

use crate::file_advice::file_advice;
use crate::page_reason;

/// Why the store did not save the settings. The text has no full path, because the path can have
/// the name of the user. The log has it.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error(
        "cannot save the settings: Phi cannot read settings.toml ({reason}). {}",
        file_advice(*reason)
    )]
    Unreadable { reason: ErrorKind },
    /// The game could not use this text at its next start.
    #[error("cannot save the settings: {0}")]
    Text(String),
    /// The place is the name of the file or the key in a page.
    #[error("cannot save the settings: Phi cannot copy the old {place} ({reason})")]
    KeepOld { place: String, reason: ErrorKind },
    #[error("cannot save the settings: Phi cannot write {place} ({reason})")]
    Write { place: String, reason: ErrorKind },
    #[error(
        "cannot save the settings: Phi cannot find the home folder of the user, so the settings \
         go away when the game closes"
    )]
    NoUserFolder,
    #[error("cannot save the settings: {}", page_reason::blocked(*reason))]
    Blocked { reason: ErrorKind },
    #[error("cannot save the settings: the browser cannot read {key} ({reason})")]
    UnreadableValue { key: String, reason: ErrorKind },
}
