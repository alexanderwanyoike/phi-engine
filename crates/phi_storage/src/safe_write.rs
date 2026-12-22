//! The steps of a safe write. docs/ARCHITECTURE.md (A safe write) gives their order. Each step
//! is a function, so that a test can end the process between two steps.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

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

/// Makes the old save the backup, or copies it to a new name if it is damaged. It reads the
/// file again, because a different copy of the game can write it while this one runs.
fn keep_old_save(folder: &SaveFolder, id: &SlotId) -> io::Result<()> {
    let main_file = folder.main_file(id);
    match folder.read_slot(id).main {
        StoredCopy::Good(_) => std::fs::rename(&main_file, folder.backup_file(id)),
        StoredCopy::Damaged => copy_to_free_name(&main_file, |number| folder.bad_file(id, number)),
        _ => Ok(()),
    }
}

/// Copies a damaged file to the first free name. A rename is not safe here, because it
/// replaces a file that has the new name.
fn copy_to_free_name(file: &Path, name: impl Fn(u32) -> PathBuf) -> io::Result<()> {
    let mut damaged = File::open(file)?;
    let mut number = 1;
    let mut copy = loop {
        match create_new(&name(number)) {
            Ok(copy) => break copy,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    };
    io::copy(&mut damaged, &mut copy)?;
    copy.sync_all()
}

fn create_new(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // The mode of the save files, which `tempfile` makes.
        options.mode(0o600);
    }
    options.open(path)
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
