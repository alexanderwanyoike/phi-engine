//! The steps of a safe write. docs/ARCHITECTURE.md (A safe write) gives their order. Each step
//! is a function, so that a test can end the process between two steps.

use std::io::{self, Write};
use std::path::Path;

use tempfile::{NamedTempFile, TempPath};

use crate::bad_copy::BadCopy;
use crate::folder_sync::{make_folder, sync_folder};
use crate::locked_file_retry::LockedFileRetry;
use crate::old_save::OldSave;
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
        return WriteEnd::failed(job.id, error, Some(old_save.backup));
    }
    old_save.copies.into_iter().for_each(BadCopy::keep);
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
        make_folder(&slot_folder)?;
        let mut file = NamedTempFile::new_in(&slot_folder)?;
        file.write_all(job.text.as_bytes())?;
        file.as_file().sync_all()?;
        Ok(file.into_temp_path())
    };
    write().map_err(|error| write_error(folder, &job.id, &error))
}

/// Makes the old save the backup, and copies each save that the game could not use to a new name.
/// It reads the files again, because a different copy of the game can write them while this one
/// runs.
fn keep_old_save(
    folder: &SaveFolder,
    job: &WriteJob,
    is_known: bool,
) -> Result<OldSave, WriteError> {
    let slot = folder.read_slot(&job.id);
    let has_refused_backup = job.refuses(&slot.backup);
    let slot = job.check_old_save(slot, is_known)?;
    let main_file = folder.main_file(&job.id);
    let backup_file = folder.backup_file(&job.id);
    let copy = |file: &Path| {
        BadCopy::new(file, |number| folder.bad_file(&job.id, number))
            .map_err(|error| copy_error(folder, &job.id, &error))
    };
    let mut copies = Vec::new();
    if matches!(slot.main, StoredCopy::Damaged) {
        copies.push(copy(&main_file)?);
    }
    if has_refused_backup {
        copies.push(copy(&backup_file)?);
    }
    if !matches!(slot.main, StoredCopy::Good(_)) {
        return Ok(OldSave {
            backup: slot.backup,
            copies,
        });
    }
    LockedFileRetry::run(|| std::fs::rename(&main_file, &backup_file))
        .map_err(|error| write_error(folder, &job.id, &error))?;
    // The refused backup is not in its place now, so its copy must also stay after a failed write.
    copies.into_iter().for_each(BadCopy::keep);
    Ok(OldSave {
        backup: slot.main,
        copies: Vec::new(),
    })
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
    tracing::error!(path = %path.display(), %error, "Cannot copy the old save file");
    WriteError::KeepOld {
        id: id.clone(),
        reason: error.kind(),
    }
}

#[cfg(test)]
mod tests;
