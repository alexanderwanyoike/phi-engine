use std::path::{Path, PathBuf};

/// The folder of the files of one game, in a folder of the user.
pub fn game_folder(user_folder: &Path, game: &str) -> PathBuf {
    user_folder.join("phi").join("games").join(game)
}
