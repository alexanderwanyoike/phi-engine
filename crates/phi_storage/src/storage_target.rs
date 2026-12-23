#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(not(target_arch = "wasm32"))]
use crate::game_folder::game_folder;

/// Where a store keeps its data. The default is memory, so a test must ask for real files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StorageTarget {
    /// The data goes away when the game closes.
    #[default]
    Memory,
    /// The folders of the user. Each game has a folder of its own in them.
    #[cfg(not(target_arch = "wasm32"))]
    Folders {
        /// The folder for the settings.
        config: PathBuf,
        /// The folder for the saves.
        data: PathBuf,
    },
    /// One folder that has only the files of this game, such as a folder for the tests of an
    /// agent. It has `settings.toml` and the saves in `saves`, with no folder for the name of the
    /// game.
    #[cfg(not(target_arch = "wasm32"))]
    GameFolder { path: PathBuf },
    /// The user has no home folder. The data is in memory, and each save fails with this reason.
    #[cfg(not(target_arch = "wasm32"))]
    NoUserFolder,
    /// `localStorage` of the page. Each key has the name of the game.
    #[cfg(target_arch = "wasm32")]
    Browser,
}

#[cfg(not(target_arch = "wasm32"))]
impl StorageTarget {
    /// The folder with the settings file of the game, if the store has files.
    pub(crate) fn settings_folder(&self, game: &str) -> Option<PathBuf> {
        match self {
            Self::Folders { config, .. } => Some(game_folder(config, game)),
            Self::GameFolder { path } => Some(path.clone()),
            Self::Memory | Self::NoUserFolder => None,
        }
    }
}
