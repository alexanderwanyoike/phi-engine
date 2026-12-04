use phi_render::{
    CaptureCallback, FrameDesc, FramePresentation, FrameRenderer, FrameStats, RenderLevel,
};
use phi_ui::UiFonts;

use crate::{RenderError, WindowedRenderer};

impl FrameRenderer for WindowedRenderer {
    type Error = RenderError;

    fn level(&self) -> RenderLevel {
        self.caps().level
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), Self::Error> {
        WindowedRenderer::resize(self, width, height)
    }

    fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<FramePresentation, Self::Error> {
        self.present_frame(frame, fonts)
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
