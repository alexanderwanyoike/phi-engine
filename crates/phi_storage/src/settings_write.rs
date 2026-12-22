use std::io;

use crate::bad_copy::BadCopy;
use crate::folder_sync::sync_folder;
use crate::new_file::NewFile;
use crate::settings_error::SettingsError;
use crate::settings_folder::SettingsFolder;
use crate::settings_job::SettingsJob;
use crate::stored_settings::StoredSettings;
use crate::write_state::WriteState;

/// Replaces the settings file. A stop at any point leaves the old settings or the new ones.
pub(crate) fn write_settings(folder: &SettingsFolder, job: &SettingsJob) -> WriteState {
    match replace(folder, job) {
        Ok(()) => WriteState::Saved,
        Err(error) => error.into(),
    }
}

fn replace(folder: &SettingsFolder, job: &SettingsJob) -> Result<(), SettingsError> {
    let write_error = |error: io::Error| {
        let path = folder.file();
        tracing::error!(path = %path.display(), %error, "Cannot write the settings file");
        SettingsError::Write {
            place: SettingsFolder::FILE.to_owned(),
            reason: error.kind(),
        }
    };
    let new_file = NewFile::write(folder.path(), &job.text).map_err(write_error)?;
    let old_file = keep_old_file(folder, job)?;
    new_file.put_in_place(&folder.file()).map_err(write_error)?;
    if let Some(copy) = old_file {
        let path = copy.path().display();
        tracing::warn!(%path, "The old settings file has a new name, because the game did not use it");
        copy.keep();
    }
    sync_folder(folder.path());
    Ok(())
}

/// Copies a file whose values the game does not have to a new name. It reads the file again,
/// because a person or a newer version of the game can write it while this game runs.
fn keep_old_file(
    folder: &SettingsFolder,
    job: &SettingsJob,
) -> Result<Option<BadCopy>, SettingsError> {
    let text = match folder.read() {
        StoredSettings::Absent => return Ok(None),
        StoredSettings::Text { text, .. } => text,
        StoredSettings::Unreadable { reason } => return Err(SettingsError::Unreadable { reason }),
    };
    let fault_now = (job.check)(&text).err();
    let Some(fault) = fault_now.as_ref().or(job.start_fault.as_ref()) else {
        return Ok(None);
    };
    let path = folder.file();
    BadCopy::new(&path, |number| folder.kept_file(fault, number))
        .map(Some)
        .map_err(|error| {
            tracing::error!(path = %path.display(), %error, "Cannot copy the old settings file");
            SettingsError::KeepOld {
                place: SettingsFolder::FILE.to_owned(),
                reason: error.kind(),
            }
        })
}

#[cfg(test)]
mod tests;
