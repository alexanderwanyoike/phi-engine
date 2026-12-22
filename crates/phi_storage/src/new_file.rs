use std::io::{self, Write};
use std::path::Path;

use tempfile::{NamedTempFile, TempPath};

use crate::folder_sync::make_folder;
use crate::locked_file_retry::LockedFileRetry;

/// A complete new file with a temporary name, which goes away if it does not get its place.
pub(crate) struct NewFile(TempPath);

impl NewFile {
    /// Writes the text to the folder of the old file, so that the rename stays on one disk.
    pub(crate) fn write(folder: &Path, text: &str) -> io::Result<Self> {
        make_folder(folder)?;
        let mut file = NamedTempFile::new_in(folder)?;
        file.write_all(text.as_bytes())?;
        file.as_file().sync_all()?;
        Ok(Self(file.into_temp_path()))
    }

    /// Replaces the file at the path in one step.
    pub(crate) fn put_in_place(self, path: &Path) -> io::Result<()> {
        let mut retry = LockedFileRetry::new();
        let mut file = self.0;
        while let Err(error) = file.persist(path) {
            if !retry.waits_for(&error.error) {
                return Err(error.error);
            }
            file = error.path;
        }
        Ok(())
    }
}
