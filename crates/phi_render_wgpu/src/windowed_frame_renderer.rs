use phi_render::{CaptureCallback, FrameDesc, FrameRenderer, FrameStats, RenderLevel};
use phi_ui::UiFonts;

use crate::{RenderError, WindowedRenderer};

impl FrameRenderer for WindowedRenderer {
    type Error = RenderError;

    fn level(&self) -> RenderLevel {
        self.caps().level
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), Self::Error> {
        WindowedRenderer::resize(self, width, height);
        Ok(())
    }

    fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(), Self::Error> {
        WindowedRenderer::render(self, frame, fonts)
    }

    fn capture(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: CaptureCallback<Self::Error>,
    ) {
        WindowedRenderer::capture(self, frame, fonts, done);
    }

    fn stats(&self) -> FrameStats {
        self.frame_stats()
    }
}
