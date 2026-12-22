use std::io::ErrorKind;

/// What the settings file, or the value in a page, was at the start of the game.
#[derive(Debug, Default)]
pub(crate) enum StoredSettings {
    #[default]
    Absent,
    Text {
        text: Vec<u8>,
        /// The full path or the key, only for the log.
        place: String,
    },
    /// Nobody saw the settings of the player, so nothing must replace them.
    Unreadable { reason: ErrorKind },
}
