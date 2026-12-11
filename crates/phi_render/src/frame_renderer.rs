use std::error::Error;

use phi_ui::UiFonts;

use crate::{FrameDesc, FramePresentation, FrameStats, MaterialStates, RenderLevel, RgbaImage};

/// The smallest width and height of a headless capture in physical pixels.
pub const HEADLESS_CAPTURE_MIN_SIDE: u32 = 16;

/// Increases each dimension below the headless capture minimum to that minimum.
pub fn headless_capture_size(width: u32, height: u32) -> (u32, u32) {
    (
        width.max(HEADLESS_CAPTURE_MIN_SIDE),
        height.max(HEADLESS_CAPTURE_MIN_SIDE),
    )
}

/// Receives RGBA pixels when the renderer has finished its readback.
#[cfg(not(target_arch = "wasm32"))]
pub type CaptureCallback<E> = Box<dyn FnOnce(Result<RgbaImage, E>) + Send + 'static>;

/// Receives RGBA pixels when the renderer has finished its readback.
#[cfg(target_arch = "wasm32")]
pub type CaptureCallback<E> = Box<dyn FnOnce(Result<RgbaImage, E>) + 'static>;

/// Draws a frame description without depending on any particular graphics backend.
pub trait FrameRenderer {
    /// A failure reported by this backend.
    type Error: Error;

    /// The rendering level in use.
    fn level(&self) -> RenderLevel;

    /// Changes the output size in physical pixels.
    ///
    /// # Errors
    /// Returns the backend's error if the new size cannot be used.
    fn resize(&mut self, width: u32, height: u32) -> Result<(), Self::Error>;

    /// Draws the frame using the supplied interface fonts and reports its presentation outcome.
    ///
    /// # Errors
    /// Returns the backend's error if it cannot draw the frame.
    fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<FramePresentation, Self::Error>;

    /// Draws the frame and gives `done` an RGBA image or an error.
    /// A GPU readback in the browser can finish on a later frame.
    fn capture(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: CaptureCallback<Self::Error>,
    );

    /// Gives the latest rendering statistics.
    fn stats(&self) -> FrameStats;

    /// Gives the states of the game material pipelines.
    fn material_states(&self) -> MaterialStates {
        MaterialStates::default()
    }
}
