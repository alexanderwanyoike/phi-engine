use crate::host_error::HostError;

/// Logs the render errors that do not stop the game.
#[derive(Default)]
pub(crate) struct FrameErrorLog;

impl FrameErrorLog {
    pub(crate) fn report(&mut self, error: &HostError) {
        tracing::warn!(%error, "Frame render error");
    }

    pub(crate) fn clear(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(run: impl FnOnce()) -> usize {
        phi_test_log::log_text(run)
            .matches("Frame render error")
            .count()
    }

    #[test]
    fn an_error_that_stays_logs_once_and_again_after_a_good_frame() {
        let mut log = FrameErrorLog::default();
        let error = HostError::Script("the texture is too large".into());

        let count = lines(|| {
            for _ in 0..3 {
                log.report(&error);
            }
            log.clear();
            log.report(&error);
        });

        assert_eq!(count, 2);
    }

    #[test]
    fn an_error_with_a_new_text_logs() {
        let mut log = FrameErrorLog::default();
        let first = HostError::Script("first".into());
        let second = HostError::Script("second".into());

        let count = lines(|| {
            log.report(&first);
            log.report(&second);
            log.report(&first);
        });

        assert_eq!(count, 3);
    }
}
