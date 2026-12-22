//! The steps of a safe write. docs/ARCHITECTURE.md (A safe write) gives their order. Each step
//! is a function, so that a test can end the process between two steps.

#[cfg(unix)]
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use tempfile::{NamedTempFile, TempPath};

use crate::save_folder::SaveFolder;
use crate::slot_id::SlotId;
use crate::stored_copy::StoredCopy;

/// Replaces the save of a slot. A stop at any point leaves the last good save.
pub(crate) fn write_save(folder: &SaveFolder, id: &SlotId, text: &str) -> io::Result<()> {
    let slot_folder = folder.of_slot(id);
    let new_file = write_new_file(&slot_folder, text)?;
    keep_old_save(folder, id)?;
    new_file.persist(folder.main_file(id))?;
    sync_folder(&slot_folder);
    Ok(())
}

/// Writes the save to a temporary file in the folder of the slot, so that the rename stays on
/// one disk.
fn write_new_file(slot_folder: &Path, text: &str) -> io::Result<TempPath> {
    std::fs::create_dir_all(slot_folder)?;
    let mut file = NamedTempFile::new_in(slot_folder)?;
    file.write_all(text.as_bytes())?;
    file.as_file().sync_all()?;
    Ok(file.into_temp_path())
}

/// Makes the old save the backup. It reads the file again, because a different copy of the
/// game can write it while this one runs.
fn keep_old_save(folder: &SaveFolder, id: &SlotId) -> io::Result<()> {
    match folder.read_slot(id).main {
        StoredCopy::Good(_) => std::fs::rename(folder.main_file(id), folder.backup_file(id)),
        _ => Ok(()),
    }
}

/// Makes the renames safe against a loss of power. The save is in its place before this, so a
/// file system that cannot do it does not make the save fail.
fn sync_folder(folder: &Path) {
    #[cfg(unix)]
    if let Err(error) = File::open(folder).and_then(|folder| folder.sync_all()) {
        tracing::warn!(path = %folder.display(), %error, "Cannot sync the save folder");
    }
    #[cfg(not(unix))]
    let _ = folder;
}
