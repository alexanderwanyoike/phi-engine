/// A window that can draw a frame when the host asks for one.
pub(crate) trait RequestFrame {
    fn request_frame(&self);
}

impl RequestFrame for winit::window::Window {
    fn request_frame(&self) {
        self.request_redraw();
    }
}
