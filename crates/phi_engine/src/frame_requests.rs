/// A window that can draw a frame when the host asks for one.
pub(crate) trait RequestFrame {
    fn request_frame(&self);
}

impl RequestFrame for winit::window::Window {
    fn request_frame(&self) {
        self.request_redraw();
    }
}

/// Asks the window for frames only while the player can see it.
///
/// wgpu 30 gives no frame at once for a hidden window, and does not wait. If the host still
/// asked for each next frame, it would use a full CPU core while the window is hidden.
#[derive(Debug)]
pub(crate) struct FrameRequests {
    visible: bool,
}

impl Default for FrameRequests {
    fn default() -> Self {
        Self { visible: true }
    }
}

impl FrameRequests {
    /// Asks for the next frame, if the window is visible.
    pub(crate) fn next_frame(&self, window: &impl RequestFrame) {
        if self.visible {
            window.request_frame();
        }
    }

    /// Records whether the window is visible. A window that becomes visible again gets a frame,
    /// because the frames stopped while it was hidden.
    pub(crate) fn set_visible(&mut self, visible: bool, window: &impl RequestFrame) {
        let was_visible = std::mem::replace(&mut self.visible, visible);
        if visible && !was_visible {
            window.request_frame();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{FrameRequests, RequestFrame};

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
        frames.set_visible(false, &window);
        frames.next_frame(&window);

        frames.set_visible(true, &window);

        assert_eq!(window.requests.get(), 1);
    }

    #[test]
    fn a_second_visible_event_asks_for_no_more_frames() {
        // The frame that the first event asked for asks for the next frame itself.
        let window = CountingWindow::default();
        let mut frames = FrameRequests::default();

        frames.set_visible(true, &window);
        frames.set_visible(false, &window);
        frames.set_visible(false, &window);

        assert_eq!(window.requests.get(), 0);
    }
}
