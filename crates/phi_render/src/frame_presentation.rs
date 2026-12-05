/// The result of drawing a frame to a window or a canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramePresentation {
    /// The renderer submitted the frame for presentation.
    Submitted,
    /// No surface image was available. No frame was submitted.
    Skipped,
}
