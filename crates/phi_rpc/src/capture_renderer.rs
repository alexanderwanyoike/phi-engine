use phi_render::{
    headless_capture_size, FrameDesc, FrameStats, RenderInfo, RenderLevel, RenderPreference,
};
use phi_render_cpu::{CpuRenderError, CpuRenderer};
use phi_render_wgpu::{HeadlessRenderer, RenderError, RenderedPng};
use phi_scene::RenderTextureId;
use phi_ui::UiFonts;

#[derive(Debug, thiserror::Error)]
pub(crate) enum CaptureError {
    #[error("Basic does not draw render textures")]
    BasicTexture,
    #[error(transparent)]
    Gpu(#[from] RenderError),
    #[error(transparent)]
    Cpu(#[from] CpuRenderError),
}

pub(crate) enum CaptureRenderer {
    Gpu(Box<HeadlessRenderer>),
    Cpu(Box<CpuRenderer>),
}

impl CaptureRenderer {
    pub(crate) fn new(
        width: u32,
        height: u32,
        preference: RenderPreference,
    ) -> Result<Self, String> {
        let (width, height) = headless_capture_size(width, height);
        let forced = preference.forced();
        if forced != Some(RenderLevel::Basic) {
            match HeadlessRenderer::new_with_level(width, height, forced) {
                Ok(renderer) => return Ok(Self::Gpu(Box::new(renderer))),
                Err(error) if error.can_fallback_to_cpu() => {
                    tracing::warn!(%error, "GPU unavailable; using Basic for the capture");
                }
                Err(error) => return Err(error.to_string()),
            }
        }
        CpuRenderer::new(width, height)
            .map(|renderer| Self::Cpu(Box::new(renderer)))
            .map_err(|error| error.to_string())
    }

    pub(crate) fn info(&self) -> RenderInfo {
        let stats = self.frame_stats();
        RenderInfo {
            level: stats.level,
            adapter: stats.adapter,
        }
    }

    pub(crate) fn frame_stats(&self) -> FrameStats {
        match self {
            Self::Gpu(renderer) => renderer.frame_stats(),
            Self::Cpu(renderer) => renderer.stats(),
        }
    }

    pub(crate) fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Gpu(renderer) => renderer.dimensions(),
            Self::Cpu(renderer) => renderer.dimensions(),
        }
    }

    pub(crate) fn resize(&mut self, size: (u32, u32)) -> Result<(), CaptureError> {
        match self {
            Self::Gpu(renderer) => renderer.resize(size.0, size.1).map_err(Into::into),
            Self::Cpu(renderer) => renderer.resize(size.0, size.1).map_err(Into::into),
        }
    }

    pub(crate) fn render_texture_to_png_bytes(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        target: RenderTextureId,
        output: (u32, u32),
    ) -> Result<RenderedPng, CaptureError> {
        match self {
            Self::Gpu(renderer) => {
                Ok(renderer.render_texture_to_png_bytes(frame, fonts, target, output)?)
            }
            Self::Cpu(_) => Err(CaptureError::BasicTexture),
        }
    }

    pub(crate) fn render_to_png_bytes(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<Vec<u8>, CaptureError> {
        Ok(match self {
            Self::Gpu(renderer) => renderer.render_to_png_bytes(frame, fonts)?,
            Self::Cpu(renderer) => renderer.render_to_png_bytes(frame, fonts)?,
        })
    }
}
