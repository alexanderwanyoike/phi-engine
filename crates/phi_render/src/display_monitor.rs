use serde::Serialize;

/// A monitor of the player. The size is in physical pixels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DisplayMonitor {
    /// The id for a patch and for the settings file. It is not a name for the player.
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}
