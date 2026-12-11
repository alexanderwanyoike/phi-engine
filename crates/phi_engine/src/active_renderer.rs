use std::time::Duration;

use phi_render::{
    CaptureCallback, FrameDesc, FramePresentation, FrameRenderer, FrameStats, RenderLevel,
};
#[cfg(all(target_arch = "wasm32", feature = "basic"))]
use phi_render_cpu::CpuCanvasRenderer as CpuPresenter;
#[cfg(not(target_arch = "wasm32"))]
use phi_render_cpu::CpuWindowRenderer as CpuPresenter;
#[cfg(not(target_arch = "wasm32"))]
use phi_render_wgpu::RenderError;
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render_wgpu::WindowedRenderer;
use phi_ui::UiFonts;

use crate::HostError;

/// The renderer of the current window or canvas.
pub(crate) enum ActiveRenderer {
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    Gpu(Box<WindowedRenderer>),
    #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
    Cpu(Box<CpuPresenter>),
}

impl ActiveRenderer {
    pub(crate) fn present_frame_timed(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(FramePresentation, Duration), HostError> {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => renderer
                .present_frame_timed(frame, fonts)
                .map_err(Into::into),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Cpu(renderer) => renderer
                .present_frame_timed(frame, fonts)
                .map_err(Into::into),
            #[cfg(all(target_arch = "wasm32", feature = "basic"))]
            Self::Cpu(renderer) => {
                let started = web_time::Instant::now();
                let presentation = renderer.render(frame, fonts)?;
                Ok((presentation, started.elapsed()))
            }
        }
    }

    pub(crate) fn record_frame_timing(&mut self, interval: Duration, cpu_time: Duration) {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => renderer.record_frame_timing(interval, cpu_time),
            #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
            Self::Cpu(renderer) => renderer.record_frame_timing(interval, cpu_time),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_vsync(&mut self, vsync: bool) -> Result<(), HostError> {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => renderer.set_vsync(vsync).map_err(Into::into),
            // The host paces Basic because softbuffer has no vsync switch.
            Self::Cpu(_) => Ok(()),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn can_fallback_to_opengl(&self, error: &RenderError) -> bool {
        matches!(self, Self::Gpu(renderer) if renderer.can_fallback_after_graphics_failure(error))
    }
}

impl FrameRenderer for ActiveRenderer {
    type Error = HostError;

    fn level(&self) -> RenderLevel {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => renderer.level(),
            #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
            Self::Cpu(renderer) => renderer.level(),
        }
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), Self::Error> {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => renderer.resize(width, height).map_err(Into::into),
            #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
            Self::Cpu(renderer) => renderer.resize(width, height).map_err(Into::into),
        }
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
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => FrameRenderer::capture(
                renderer.as_mut(),
                frame,
                fonts,
                Box::new(move |result| done(result.map_err(Into::into))),
            ),
            #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
            Self::Cpu(renderer) => renderer.capture(
                frame,
                fonts,
                Box::new(move |result| done(result.map_err(Into::into))),
            ),
        }
    }

    fn material_states(&self) -> phi_render::MaterialStates {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => FrameRenderer::material_states(renderer.as_ref()),
            #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
            Self::Cpu(renderer) => renderer.material_states(),
        }
    }

    fn stats(&self) -> FrameStats {
        match self {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            Self::Gpu(renderer) => renderer.stats(),
            #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
            Self::Cpu(renderer) => renderer.stats(),
        }
    }
}
