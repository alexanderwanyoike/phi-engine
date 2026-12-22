//! The steps of a safe write. docs/ARCHITECTURE.md (A safe write) gives their order. Each step
//! is a function, so that a test can end the process between two steps.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use tempfile::{NamedTempFile, TempPath};

use crate::loaded_save::LoadedSave;
use crate::locked_file_retry::LockedFileRetry;
use crate::old_save::OldSave;
use crate::save_data::SaveData;
use crate::save_folder::SaveFolder;
use crate::slot_id::SlotId;
use crate::stored_copy::StoredCopy;
use crate::write_end::WriteEnd;
use crate::write_error::WriteError;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// Replaces the save of a slot. A stop at any point leaves the last good save. It writes nothing
/// if a slot that is not known has a file.
pub(crate) fn write_save(folder: &SaveFolder, job: WriteJob, is_known: bool) -> WriteEnd {
    let prepared = write_new_file(folder, &job)
        .and_then(|new_file| Ok((new_file, keep_old_save(folder, &job, is_known)?)));
    let (new_file, old_save) = match prepared {
        Ok(prepared) => prepared,
        Err(error) => return WriteEnd::failed(job.id, error, None),
    };
    if let Err(error) = put_in_place(folder, &job.id, new_file) {
        // The damaged file is still in its place. Without this, each later attempt leaves one
        // more copy.
        if let Some(copy) = old_save.damaged_copy {
            remove_copy(&copy);
        }
        return WriteEnd::failed(job.id, error, Some(old_save.backup));
    }
    sync_folder(&folder.of_slot(&job.id));
    WriteEnd {
        id: job.id,
        state: WriteState::Saved,
        backup: Some(old_save.backup),
        replaced: job.refused,
    }
}

/// Writes the save to a temporary file in the folder of the slot, so that the rename stays on
/// one disk.
fn write_new_file(folder: &SaveFolder, job: &WriteJob) -> Result<TempPath, WriteError> {
    let slot_folder = folder.of_slot(&job.id);
    let write = || {
        std::fs::create_dir_all(&slot_folder)?;
        let mut file = NamedTempFile::new_in(&slot_folder)?;
        file.write_all(job.text.as_bytes())?;
        file.as_file().sync_all()?;
        Ok(file.into_temp_path())
    };
    write().map_err(|error| write_error(folder, &job.id, &error))
}

/// Makes the old save the backup, or copies it to a new name if it is damaged. It reads the
/// files again, because a different copy of the game can write them while this one runs.
fn keep_old_save(
    folder: &SaveFolder,
    job: &WriteJob,
    is_known: bool,
) -> Result<OldSave, WriteError> {
    let id = || job.id.clone();
    let mut slot = folder.read_slot(&job.id);
    let is_refused = |main: &SaveData| job.refused.iter().any(|refused| main.is_same(refused));
    if matches!(&slot.main, StoredCopy::Good(main) if is_refused(main)) {
        slot.main = StoredCopy::Damaged;
    }
    match slot.load() {
        LoadedSave::Newer => return Err(WriteError::Newer(id())),
        LoadedSave::Good(stored) if stored.version > job.version => {
            return Err(WriteError::Newer(id()));
        }
        LoadedSave::Failed { reason } => {
            return Err(WriteError::Read { id: id(), reason });
        }
        LoadedSave::Good(_) | LoadedSave::Recovered if !is_known => {
            return Err(WriteError::Unknown(id()));
        }
        LoadedSave::New | LoadedSave::Good(_) | LoadedSave::Recovered => {}
    }
    let main_file = folder.main_file(&job.id);
    let mut old_save = OldSave {
        backup: slot.backup,
        damaged_copy: None,
    };
    match slot.main {
        StoredCopy::Good(_) => {
            let backup_file = folder.backup_file(&job.id);
            LockedFileRetry::run(|| std::fs::rename(&main_file, &backup_file))
                .map_err(|error| write_error(folder, &job.id, &error))?;
            old_save.backup = slot.main;
        }
        StoredCopy::Damaged => {
            let copy = copy_to_free_name(&main_file, |number| folder.bad_file(&job.id, number))
                .map_err(|error| copy_error(folder, &job.id, &error))?;
            old_save.damaged_copy = Some(copy);
        }
        StoredCopy::Absent | StoredCopy::NewerEnvelope | StoredCopy::Unreadable { .. } => {}
    }
    Ok(old_save)
}

/// Copies a damaged file to the first free name. A rename is not safe here, because it
/// replaces a file that has the new name. It gives the path of the copy.
fn copy_to_free_name(file: &Path, name: impl Fn(u32) -> PathBuf) -> io::Result<PathBuf> {
    let mut damaged = File::open(file)?;
    let mut number = 1;
    let (path, mut copy) = loop {
        let path = name(number);
        match create_new(&path) {
            Ok(copy) => break (path, copy),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    };
    let copied = io::copy(&mut damaged, &mut copy).and_then(|_| copy.sync_all());
    if let Err(error) = copied {
        // Without this, each later attempt on a full disk leaves one more part of the file.
        remove_copy(&path);
        return Err(error);
    }
    Ok(path)
}

fn remove_copy(path: &Path) {
    if let Err(error) = LockedFileRetry::run(|| std::fs::remove_file(path)) {
        tracing::warn!(path = %path.display(), %error, "Cannot delete the copy of the damaged file");
    }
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

fn put_in_place(folder: &SaveFolder, id: &SlotId, new_file: TempPath) -> Result<(), WriteError> {
    let main_file = folder.main_file(id);
    let mut retry = LockedFileRetry::new();
    let mut new_file = new_file;
    while let Err(error) = new_file.persist(&main_file) {
        if !retry.waits_for(&error.error) {
            return Err(write_error(folder, id, &error.error));
        }
        new_file = error.path;
    }
    Ok(())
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

fn write_error(folder: &SaveFolder, id: &SlotId, error: &io::Error) -> WriteError {
    let path = folder.main_file(id);
    tracing::error!(path = %path.display(), %error, "Cannot write the save file");
    WriteError::Write {
        id: id.clone(),
        reason: error.kind(),
    }
}

fn copy_error(folder: &SaveFolder, id: &SlotId, error: &io::Error) -> WriteError {
    let path = folder.main_file(id);
    tracing::error!(path = %path.display(), %error, "Cannot copy the damaged save file");
    WriteError::KeepDamaged {
        id: id.clone(),
        reason: error.kind(),
    }
}

#[cfg(test)]
mod tests;
