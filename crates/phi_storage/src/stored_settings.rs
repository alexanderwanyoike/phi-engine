use std::io::ErrorKind;

/// What the settings file was at the start of the game.
#[derive(Debug, Default)]
#[cfg_attr(
    target_arch = "wasm32",
    expect(dead_code, reason = "a page does not keep settings yet")
)]
pub(crate) enum StoredSettings {
    #[default]
    Absent,
    Text {
        text: Vec<u8>,
        /// The full path, only for the log.
        place: String,
    },
    /// Nobody saw the settings of the player, so nothing must replace them.
    Unreadable { reason: ErrorKind },
}
