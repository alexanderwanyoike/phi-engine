use crate::host_error::HostError;

/// Logs the render errors that do not stop the game.
#[derive(Default)]
pub(crate) struct FrameErrorLog;

impl FrameErrorLog {
    pub(crate) fn report(&mut self, error: &HostError) {
        tracing::warn!(%error, "Frame render error");
    }
}
