use std::io::ErrorKind;

use thiserror::Error;

use crate::file_advice::file_advice;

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
    #[error("cannot save the settings: Phi cannot copy the old settings.toml ({0})")]
    KeepOld(ErrorKind),
    #[error("cannot save the settings: Phi cannot write settings.toml ({0})")]
    Write(ErrorKind),
    #[error(
        "cannot save the settings: Phi cannot find the home folder of the user, so the settings \
         go away when the game closes"
    )]
    NoUserFolder,
    #[error("cannot save the settings: this version of Phi does not save settings in a browser")]
    Browser,
}
