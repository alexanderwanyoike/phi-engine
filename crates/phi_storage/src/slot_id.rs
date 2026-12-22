use std::fmt;

use crate::save_name::SaveName;

/// One slot of one save, such as the profile of a player.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SlotId {
    pub file: SaveName,
    pub slot: SaveName,
}

impl SlotId {
    /// The names for the damaged copies are `main.bad`, `main.bad-2` and so on.
    pub(crate) fn damaged_name(&self, number: u32) -> String {
        match number {
            1 => format!("{}.bad", self.slot),
            _ => format!("{}.bad-{number}", self.slot),
        }
    }

    /// The main file inside the folder of the game, for an error text.
    pub(crate) fn main_file(&self) -> String {
        format!("{self}.json")
    }

    /// The backup file inside the folder of the game, for an error text.
    pub(crate) fn backup_file(&self) -> String {
        format!("{self}.bak.json")
    }
}

/// The place inside the folder of the game or inside its keys in a page. An error text for a
/// script uses it, because the full path has the name of the user.
impl fmt::Display for SlotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "saves/{}/{}", self.file, self.slot)
    }
}
