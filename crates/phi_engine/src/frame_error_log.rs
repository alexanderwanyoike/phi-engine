use crate::host_error::HostError;

/// Logs the render errors that do not stop the game, each one once and not on each frame, as
/// `UiStatus::report_text_error` does.
#[derive(Default)]
pub(crate) struct FrameErrorLog {
    last: Option<String>,
}

impl FrameErrorLog {
    pub(crate) fn report(&mut self, error: &HostError) {
        let text = error.to_string();
        if self.last.as_deref() != Some(text.as_str()) {
            tracing::warn!(error = %text, "Frame render error");
            self.last = Some(text);
        }
    }

    /// Forgets the last error after a good frame, so that the error logs again if it comes back.
    pub(crate) fn clear(&mut self) {
        self.last = None;
    }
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
