use std::path::Path;

use phi_storage::{Storage, StorageTarget};

/// The store of a game that starts with this user folder.
pub fn open(folder: &Path, game: &str) -> Storage {
    let data = folder.to_path_buf();
    Storage::open(
        StorageTarget::Folders {
            config: data.clone(),
            data,
        },
        game,
    )
}
