use std::{
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};

use phi_render::{
    CaptureCallback, FrameDesc, FramePresentation, FrameRenderer, FrameStats, RenderLevel,
};
use phi_ui::UiFonts;
use winit::window::Window;

use crate::{CpuRenderError, CpuRenderer};

/// Presents the Basic renderer's pixels directly to a native window.
pub struct CpuWindowRenderer {
    cpu: CpuRenderer,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
}

impl CpuWindowRenderer {
    /// Creates a CPU renderer and its native presentation surface.
    pub fn new(window: Arc<Window>) -> Result<Self, CpuRenderError> {
        let size = window.inner_size();
        let (width, height) = (size.width.max(1), size.height.max(1));
        let context = softbuffer::Context::new(Arc::clone(&window)).map_err(present)?;
        let mut surface = softbuffer::Surface::new(&context, window).map_err(present)?;
        surface
            .resize(nonzero(width), nonzero(height))
            .map_err(present)?;
        Ok(Self {
            cpu: CpuRenderer::new(width, height)?,
            surface,
        })
    }

    /// Measures CPU rasterization and pixel copies outside surface acquisition and presentation.
    pub fn present_frame_timed(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(FramePresentation, Duration), CpuRenderError> {
        let raster_start = Instant::now();
        self.cpu.render(frame, fonts)?;
        let raster_time = raster_start.elapsed();

        let mut buffer = self.surface.buffer_mut().map_err(present)?;
        let copy_start = Instant::now();
        for (dst, pixel) in buffer
            .iter_mut()
            .zip(self.cpu.rgba().as_chunks::<4>().0.iter())
        {
            *dst = u32::from(pixel[0]) << 16 | u32::from(pixel[1]) << 8 | u32::from(pixel[2]);
        }
        let cpu_work = raster_time + copy_start.elapsed();
        buffer.present().map_err(present)?;
        Ok((FramePresentation::Submitted, cpu_work))
    }

    /// Updates the timing reported to the window host.
    pub fn record_frame_timing(&mut self, interval: Duration, cpu_time: Duration) {
        self.cpu.record_frame_timing(interval, cpu_time);
    }
}

impl FrameRenderer for CpuWindowRenderer {
    type Error = CpuRenderError;

    fn level(&self) -> RenderLevel {
        self.cpu.level()
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), Self::Error> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.surface
            .resize(nonzero(width), nonzero(height))
            .map_err(present)?;
        self.cpu.resize(width, height)
    }

    fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<FramePresentation, Self::Error> {
        self.present_frame_timed(frame, fonts)
            .map(|(presentation, _)| presentation)
    }

    fn capture(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: CaptureCallback<Self::Error>,
    ) {
        self.cpu.capture(frame, fonts, done);
    }

    fn stats(&self) -> FrameStats {
        self.cpu.stats()
    }
}

fn present(error: softbuffer::SoftBufferError) -> CpuRenderError {
    CpuRenderError::Present(error.to_string())
}
fn nonzero(value: u32) -> NonZeroU32 {
    NonZeroU32::new(value).unwrap_or(NonZeroU32::MIN)
}
