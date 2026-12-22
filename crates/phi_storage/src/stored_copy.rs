use crate::save_data::SaveData;

/// What a copy of a save was at the start of the game.
#[derive(Debug, Clone)]
pub enum StoredCopy {
    Good(SaveData),
    /// The text is not a save.
    Damaged,
}
