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
        self.capture_rgba(frame, fonts, done);
    }

    fn stats(&self) -> FrameStats {
        self.frame_stats()
    }

    fn material_states(&self) -> phi_render::MaterialStates {
        WindowedRenderer::material_states(self)
    }
}

#[cfg(test)]
mod tests {
    use phi_render::RgbaImage;

    use super::*;

    #[test]
    fn the_capture_callback_receives_rgba_pixels() {
        let rgba = image::Rgba([32, 64, 128, 255]);
        let callback: CaptureCallback<RenderError> =
            Box::new(move |captured: Result<RgbaImage, RenderError>| {
                let captured = captured.expect("a captured frame");
                assert_eq!(captured.dimensions(), (2, 3));
                assert_eq!(*captured.get_pixel(1, 2), rgba);
            });
        callback(Ok(RgbaImage::from_pixel(2, 3, rgba)));
    }
}
