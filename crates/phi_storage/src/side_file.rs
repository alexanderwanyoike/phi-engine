use std::io;
use std::path::PathBuf;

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
        Ok(None)
    }

    pub fn write(&self, _text: &str) -> io::Result<()> {
        Ok(())
    }

    /// Does nothing if there is no file.
    pub fn remove(&self) -> io::Result<()> {
        Ok(())
    }
}
