use std::io;
use std::time::Duration;

/// Decides if a change of a file that failed gets one more attempt. On Windows, a virus scanner
/// can lock a new file for a short time. Godot also tries for about 1 second:
/// https://github.com/godotengine/godot/blob/4.4-stable/drivers/windows/file_access_windows.cpp
pub(crate) struct LockedFileRetry {
    attempts_left: u32,
    pause: Duration,
}

impl LockedFileRetry {
    pub(crate) fn new() -> Self {
        Self {
            attempts_left: if cfg!(windows) { 20 } else { 0 },
            pause: Duration::from_millis(50),
        }
    }

    /// Does the change until it is done or no attempt is left.
    pub(crate) fn run(change: impl Fn() -> io::Result<()>) -> io::Result<()> {
        let mut retry = Self::new();
        while let Err(error) = change() {
            if !retry.waits_for(&error) {
                return Err(error);
            }
        }
        Ok(())
    }

    /// True after a pause, if a program can have the file open and an attempt is left.
    pub(crate) fn waits_for(&mut self, error: &io::Error) -> bool {
        // ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION and ERROR_LOCK_VIOLATION
        let is_locked = matches!(error.raw_os_error(), Some(5 | 32 | 33));
        if !is_locked || self.attempts_left == 0 {
            return false;
        }
        self.attempts_left -= 1;
        std::thread::sleep(self.pause);
        true
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::time::Duration;

    use super::LockedFileRetry;

    #[test]
    fn a_locked_file_gets_a_limited_number_of_attempts() {
        let mut retry = LockedFileRetry {
            attempts_left: 2,
            pause: Duration::ZERO,
        };
        let not_found = io::Error::from_raw_os_error(2);
        let locked = io::Error::from_raw_os_error(32);

        assert!(!retry.waits_for(&not_found));
        assert!(retry.waits_for(&locked));
        assert!(retry.waits_for(&locked));
        assert!(!retry.waits_for(&locked));
    }
}
