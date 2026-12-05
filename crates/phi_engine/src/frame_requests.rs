use crate::request_frame::RequestFrame;

/// Asks the window for frames only while the player can see it. docs/ARCHITECTURE.md (Window
/// Host) gives the reason.
#[derive(Debug, Default)]
pub(crate) struct FrameRequests {
    occluded: bool,
    no_size: bool,
}

impl FrameRequests {
    pub(crate) fn next_frame(&self, window: &impl RequestFrame) {
        if self.visible() {
            window.request_frame();
        }
    }

    /// Records whether winit says that the window is visible (`Occluded`).
    pub(crate) fn set_visible(&mut self, visible: bool, window: &impl RequestFrame) -> bool {
        self.change(window, |frames| frames.occluded = !visible)
    }

    /// Records the size of the window in pixels. A minimized window can have no size.
    pub(crate) fn set_size(&mut self, width: u32, height: u32, window: &impl RequestFrame) -> bool {
        self.change(window, |frames| frames.no_size = width == 0 || height == 0)
    }

    fn visible(&self) -> bool {
        !self.occluded && !self.no_size
    }

    /// A window that becomes visible again gets a frame, because the frames stopped while it
    /// was hidden.
    fn change(&mut self, window: &impl RequestFrame, change: impl FnOnce(&mut Self)) -> bool {
        let was_visible = self.visible();
        change(self);
        let restored = self.visible() && !was_visible;
        if restored {
            window.request_frame();
        }
        restored
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::FrameRequests;
    use crate::request_frame::RequestFrame;

    #[derive(Default)]
    struct CountingWindow {
        requests: Cell<u32>,
    }

    impl RequestFrame for CountingWindow {
        fn request_frame(&self) {
            self.requests.set(self.requests.get() + 1);
        }
    }

    #[test]
    fn a_visible_window_gets_a_request_after_each_frame() {
        let window = CountingWindow::default();
        let frames = FrameRequests::default();

        for _ in 0..3 {
            frames.next_frame(&window);
        }

        assert_eq!(window.requests.get(), 3);
    }

    #[test]
    fn a_hidden_window_gets_no_frame_requests() {
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();

        frames.set_visible(false, &window);
        for _ in 0..100 {
            frames.next_frame(&window);
        }

        assert_eq!(window.requests.get(), 0);
    }

    #[test]
    fn a_window_that_becomes_visible_again_gets_one_frame_request() {
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();
        assert!(!frames.set_visible(false, &window));
        frames.next_frame(&window);

        assert!(frames.set_visible(true, &window));

        assert_eq!(window.requests.get(), 1);
    }

    #[test]
    fn a_second_visible_event_asks_for_no_more_frames() {
        // The frame that the first event asked for asks for the next frame itself.
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();

        frames.set_visible(false, &window);
        frames.set_visible(true, &window);
        frames.set_visible(true, &window);

        assert_eq!(window.requests.get(), 1);
    }

    #[test]
    fn a_window_with_no_size_gets_no_frame_requests() {
        // Windows gives a minimized window the size 0 x 0 and no Occluded event.
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();

        frames.set_size(0, 0, &window);
        for _ in 0..100 {
            frames.next_frame(&window);
        }

        assert_eq!(window.requests.get(), 0);
    }

    #[test]
    fn a_window_that_gets_a_size_again_gets_one_frame_request() {
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();
        frames.set_size(0, 0, &window);

        assert!(frames.set_size(1280, 800, &window));
        assert!(!frames.set_size(1280, 800, &window));

        assert_eq!(window.requests.get(), 1);
    }

    #[test]
    fn a_hidden_window_that_gets_a_size_stays_hidden() {
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();
        frames.set_visible(false, &window);
        frames.set_size(0, 0, &window);

        frames.set_size(1280, 800, &window);
        frames.next_frame(&window);

        assert_eq!(window.requests.get(), 0);
    }
}
