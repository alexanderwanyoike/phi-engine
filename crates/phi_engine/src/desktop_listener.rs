use crate::host_error::HostError;
use crate::host_listener::HostListener;

/// A desktop window that cannot go on stops the program with the error.
pub(crate) struct DesktopListener;

impl HostListener for DesktopListener {
    fn started(&mut self) {}

    fn failed(&mut self, error: HostError) {
        panic!("{error}");
    }
}
