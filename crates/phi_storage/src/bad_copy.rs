use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use crate::locked_file_retry::LockedFileRetry;

/// A copy of a file that the game could not use. The drop removes the copy, because the file is
/// still in its place after a failed write. Without this, each later attempt leaves one more copy.
pub(crate) struct BadCopy {
    path: PathBuf,
    is_kept: bool,
}

impl BadCopy {
    /// Copies the file to the first free name. A rename is not safe here, because it replaces a
    /// file that has the new name.
    pub(crate) fn new(file: &Path, name: impl Fn(u32) -> PathBuf) -> io::Result<Self> {
        let mut old = File::open(file)?;
        let mut number = 1;
        let (path, mut file) = loop {
            let path = name(number);
            match create_new(&path) {
                Ok(file) => break (path, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                Err(error) => return Err(error),
            }
        };
        let copy = Self {
            path,
            is_kept: false,
        };
        let copied = io::copy(&mut old, &mut file).and_then(|_| file.sync_all());
        // Windows does not remove a file that is open.
        drop(file);
        copied.map(|()| copy)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Keeps the copy, because the old file goes out of its place.
    pub(crate) fn keep(mut self) {
        self.is_kept = true;
    }
}

impl Drop for BadCopy {
    fn drop(&mut self) {
        if self.is_kept {
            return;
        }
        if let Err(error) = LockedFileRetry::run(|| std::fs::remove_file(&self.path)) {
            let path = self.path.display();
            tracing::warn!(%path, %error, "Cannot delete the copy of the damaged file");
        }
    }
}

fn create_new(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // The mode of the files that `tempfile` makes.
        options.mode(0o600);
    }
    options.open(path)
}
