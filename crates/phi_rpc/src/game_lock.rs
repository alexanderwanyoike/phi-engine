use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

use crate::data_folder::{create_data_folder, data_folder};

const LOCK_FILE: &str = "rpc.lock";

/// A lock that a game holds while other programs can control it. The system releases the lock
/// when the game stops, also after a crash. A different program cannot take it while the game runs.
pub struct GameLock {
    _file: File,
}

impl GameLock {
    pub fn acquire(project_dir: &Path) -> io::Result<Self> {
        let path = create_data_folder(project_dir)?.join(LOCK_FILE);
        let file = open_lock_file(&path, true).map_err(|err| with_path(&path, err))?;
        // A different user must not open an old lock file, so it cannot hold the lock.
        #[cfg(unix)]
        file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "another game already uses RPC for this project, or a program holds {} now. Try again.",
                    path.display()
                ),
            )),
            Err(TryLockError::Error(err)) => Err(with_path(&path, err)),
        }
    }

    /// Returns true if a running game holds the lock of the project.
    pub fn is_held(project_dir: &Path) -> io::Result<bool> {
        let path = data_folder(project_dir).join(LOCK_FILE);
        let file = match open_lock_file(&path, false) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(err) => return Err(with_path(&path, err)),
        };
        match file.try_lock_shared() {
            Ok(()) => {
                // Release the lock at once, so that a game that starts now can take it.
                file.unlock().map_err(|err| with_path(&path, err))?;
                Ok(false)
            }
            Err(TryLockError::WouldBlock) => Ok(true),
            Err(TryLockError::Error(err)) => Err(with_path(&path, err)),
        }
    }
}

fn with_path(path: &Path, err: io::Error) -> io::Error {
    io::Error::new(err.kind(), format!("{}: {err}", path.display()))
}

fn open_lock_file(path: &Path, create: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(create);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    options.open(path)
}
