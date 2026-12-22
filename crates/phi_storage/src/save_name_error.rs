use thiserror::Error;

/// Why a text cannot be the name of a save or of a slot.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SaveNameError {
    #[error("a save name has 1 to 64 letters, digits, - and _, such as 'progress', and not '{0}'")]
    Characters(String),
    #[error("'{0}' is the name of a device on Windows, so a save cannot have this name")]
    Device(String),
}
