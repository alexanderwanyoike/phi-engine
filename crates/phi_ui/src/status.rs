/// The problems of the interface that the game cannot see in its own state, such as text that
/// the renderer cannot draw. The renderer keeps it for its last frame.
#[derive(Debug, Default)]
pub struct UiStatus {
    text_error: Option<String>,
}

impl UiStatus {
    /// Keeps a text error. Returns true if it is not the error that the status already has,
    /// so that the caller logs each error once and not on each frame.
    pub fn report_text_error(&mut self, error: &str) -> bool {
        if self.text_error.as_deref() == Some(error) {
            return false;
        }
        self.text_error = Some(error.to_owned());
        true
    }

    /// Forgets the text error after a frame that drew all its text.
    pub fn clear_text_error(&mut self) {
        self.text_error = None;
    }

    /// The last text error.
    pub fn text_error(&self) -> Option<&str> {
        self.text_error.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = "the glyph atlas is full";

    #[test]
    fn a_text_error_is_reported_once_and_kept() {
        let mut status = UiStatus::default();
        assert!(status.report_text_error(FULL), "the first report");
        assert!(!status.report_text_error(FULL), "the same error again");
        assert_eq!(status.text_error(), Some(FULL));
    }

    #[test]
    fn a_different_text_error_is_reported_again() {
        let mut status = UiStatus::default();
        status.report_text_error(FULL);
        assert!(status.report_text_error("the text cannot be drawn"));
        assert_eq!(status.text_error(), Some("the text cannot be drawn"));
    }

    #[test]
    fn a_text_error_that_comes_back_after_a_good_frame_is_reported_again() {
        let mut status = UiStatus::default();
        status.report_text_error(FULL);
        status.clear_text_error();
        assert_eq!(status.text_error(), None);
        assert!(status.report_text_error(FULL));
    }
}
