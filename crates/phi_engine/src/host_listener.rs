use crate::host_error::HostError;

/// Gets the start and the failure of a game in a window host.
pub trait HostListener {
    /// The renderer is ready, and the game runs.
    fn started(&mut self);

    /// The game stopped, or did not start, because of this error.
    fn failed(&mut self, error: HostError);
}
