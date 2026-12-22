use std::path::{Path, PathBuf};

use crate::support::GAME;

/// The file of the slot `progress/main` in this user folder.
pub fn main_file(folder: &Path) -> PathBuf {
    folder
        .join("phi")
        .join("games")
        .join(GAME)
        .join("saves/progress/main.json")
}
