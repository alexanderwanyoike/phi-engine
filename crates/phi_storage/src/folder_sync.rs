//! Changes of a folder that stay after a loss of power. A file system that cannot sync a folder
//! does not make a save or a delete fail, because the change is already done.

use std::io;
use std::path::Path;

/// Writes the new names in a folder and the removes from it to the disk.
pub(crate) fn sync_folder(folder: &Path) {
    #[cfg(unix)]
    if let Err(error) = std::fs::File::open(folder).and_then(|folder| folder.sync_all()) {
        tracing::warn!(path = %folder.display(), %error, "Cannot sync the save folder");
    }
    #[cfg(not(unix))]
    let _ = folder;
}

/// Makes the folder with its parents. The name of a new folder is in its parent, so each parent
/// gets a sync.
pub(crate) fn make_folder(folder: &Path) -> io::Result<()> {
    let new_folders = folder.ancestors().take_while(|path| !path.exists());
    let parents: Vec<&Path> = new_folders.filter_map(Path::parent).collect();
    std::fs::create_dir_all(folder)?;
    for parent in parents {
        sync_folder(parent);
    }
    Ok(())
}
