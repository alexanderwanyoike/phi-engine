use std::path::{Path, PathBuf};

use crate::device_name::is_device_name;

/// The folder of the files of one game, in a folder of the user.
pub fn game_folder(user_folder: &Path, game: &str) -> PathBuf {
    user_folder
        .join("phi")
        .join("games")
        .join(folder_name(game))
}

/// The name of the game as one folder name. Each character other than a letter, a digit, a
/// space, `-` and `_` becomes `_`, so that the name is a correct folder name on Windows, macOS
/// and Linux, and cannot point to a different folder. The name of a Windows device gets a `_`.
pub(crate) fn folder_name(game_name: &str) -> String {
    let name: String = game_name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() || is_device_name(&name) {
        name + "_"
    } else {
        name
    }
}
