use std::path::PathBuf;

/// Where a store keeps its data. The default is memory, so a test must ask for real files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StorageTarget {
    /// The data goes away when the game closes.
    #[default]
    Memory,
    /// The folders of the user. Each game has a folder of its own in them.
    Folders { data: PathBuf },
}
