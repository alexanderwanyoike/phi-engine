use std::io::ErrorKind;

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
