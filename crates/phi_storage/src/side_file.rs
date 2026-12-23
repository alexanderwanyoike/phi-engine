use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::folder_sync::sync_folder;
use crate::locked_file_retry::LockedFileRetry;
use crate::new_file::NewFile;

/// A small text file next to the settings file, for the engine and not for the player. Each
/// call ends only when the disk has the change, so the file is correct also after a crash.
#[derive(Debug)]
pub struct SideFile {
    path: PathBuf,
}

impl SideFile {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Gives `None` if there is no file.
    pub fn read(&self) -> io::Result<Option<String>> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn write(&self, text: &str) -> io::Result<()> {
        let folder = self.folder();
        NewFile::write(folder, text)?.put_in_place(&self.path)?;
        sync_folder(folder);
        Ok(())
    }

    /// Does nothing if there is no file.
    pub fn remove(&self) -> io::Result<()> {
        match LockedFileRetry::run(|| fs::remove_file(&self.path)) {
            Ok(()) => {
                sync_folder(self.folder());
                Ok(())
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(&self.path)
    }
}
