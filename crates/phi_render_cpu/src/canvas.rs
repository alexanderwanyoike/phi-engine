use phi_render::{
    CaptureCallback, FrameDesc, FramePresentation, FrameRenderer, FrameStats, RenderLevel,
};
use phi_ui::UiFonts;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use crate::{CpuRenderError, CpuRenderer};

/// Presents Basic frames to the 2D context of a browser canvas.
pub struct CpuCanvasRenderer {
    renderer: CpuRenderer,
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
}

impl CpuCanvasRenderer {
    /// Opens the 2D context and allocates a renderer at the canvas size.
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, CpuRenderError> {
        let context = canvas
            .get_context("2d")
            .map_err(|error| CpuRenderError::Present(format!("open 2D context: {error:?}")))?
            .and_then(|context| context.dyn_into::<CanvasRenderingContext2d>().ok())
            .ok_or_else(|| {
                CpuRenderError::Present("the 2D canvas context is unavailable".into())
            })?;
        let renderer = CpuRenderer::new(canvas.width(), canvas.height())?;
        Ok(Self {
            renderer,
            canvas,
            context,
        })
    }

    /// Updates the renderer's frame timing statistics.
    pub fn record_frame_timing(&mut self, interval: std::time::Duration, cpu: std::time::Duration) {
        self.renderer.record_frame_timing(interval, cpu);
    }
}

impl FrameRenderer for CpuCanvasRenderer {
    type Error = CpuRenderError;

    fn level(&self) -> RenderLevel {
        self.renderer.level()
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), Self::Error> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.renderer.resize(width, height)?;
        // putImageData clips against the canvas backing store, not its CSS size.
        if self.canvas.width() != width {
            self.canvas.set_width(width);
        }
        if self.canvas.height() != height {
            self.canvas.set_height(height);
        }
        Ok(())
    }

    fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<FramePresentation, Self::Error> {
        self.renderer.render(frame, fonts)?;
        let (width, height) = self.renderer.dimensions();
        let picture = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(self.renderer.rgba()),
            width,
            height,
        )
        .map_err(|error| CpuRenderError::Present(format!("create canvas image: {error:?}")))?;
        self.context
            .put_image_data(&picture, 0.0, 0.0)
            .map_err(|error| CpuRenderError::Present(format!("draw canvas image: {error:?}")))?;
        Ok(FramePresentation::Submitted)
    }

    fn capture(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: CaptureCallback<Self::Error>,
    ) {
        self.renderer.capture(frame, fonts, done);
    }

    fn stats(&self) -> FrameStats {
        self.renderer.stats()
    }
}
