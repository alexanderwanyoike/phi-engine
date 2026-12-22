use std::fmt;

use crate::save_name::SaveName;

/// One slot of one save, such as the profile of a player.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SlotId {
    pub file: SaveName,
    pub slot: SaveName,
}

impl SlotId {
    /// The backup file inside the folder of the game, for an error text.
    pub(crate) fn backup_file(&self) -> String {
        format!("saves/{}/{}.bak.json", self.file, self.slot)
    }
}

/// The file inside the folder of the game. An error text for a script uses it, because the
/// full path has the name of the user.
impl fmt::Display for SlotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "saves/{}/{}.json", self.file, self.slot)
    }
}
