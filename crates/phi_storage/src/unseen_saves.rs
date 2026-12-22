use crate::save_name::SaveName;

/// Slots that can have data, but the store could not look for it at the start of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnseenSaves {
    /// The save, or `None` for all saves.
    pub file: Option<SaveName>,
    pub reason: String,
    /// A write keeps the data in memory. If false, it is an error.
    pub takes_saves: bool,
}
