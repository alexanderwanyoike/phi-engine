#[cfg(test)]
mod tests {
    use std::io;
    use std::time::Duration;

    use super::RenameRetry;

    #[test]
    fn a_locked_file_gets_a_limited_number_of_attempts() {
        let mut retry = RenameRetry {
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
