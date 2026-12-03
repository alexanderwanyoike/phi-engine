use std::ops::RangeInclusive;

use crate::TextScaleError;

/// The window that the interface fills, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiViewport {
    pub width: u32,
    pub height: u32,
    /// The display scale of the operating system or the browser, such as 2 on a high-density screen.
    pub display_scale: f32,
    /// The text size that the player selects, from 1 to 2. It stays when the scripts reload,
    /// because the scripts do not own it.
    pub text_scale: f32,
}

impl UiViewport {
    /// The text scales that the player can select.
    pub const TEXT_SCALES: RangeInclusive<f32> = 1.0..=2.0;

    pub fn new(width: u32, height: u32, display_scale: f32) -> Self {
        Self {
            width,
            height,
            display_scale,
            text_scale: 1.0,
        }
    }

    /// Sets the window size and the display scale. The text scale of the player does not change.
    pub fn resize(&mut self, width: u32, height: u32, display_scale: f32) {
        self.width = width;
        self.height = height;
        self.display_scale = display_scale;
    }

    /// Sets the text scale that the player selects. A scale outside `TEXT_SCALES` changes
    /// nothing and gives an error.
    pub fn set_text_scale(&mut self, scale: f32) -> Result<(), TextScaleError> {
        if !Self::TEXT_SCALES.contains(&scale) {
            return Err(TextScaleError(scale));
        }
        self.text_scale = scale;
        Ok(())
    }

    /// Physical pixels for each UI unit. A UI unit is one pixel on a 1920 by 1080 window.
    /// The display scale minimum keeps text readable on a small browser canvas.
    pub fn scale(&self) -> f32 {
        let fit = (self.width as f32 / 1920.0).min(self.height as f32 / 1080.0);
        fit.max(0.75 * self.display_scale)
    }
}

impl Default for UiViewport {
    fn default() -> Self {
        Self::new(1920, 1080, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale_at(width: u32, height: u32, display_scale: f32) -> f32 {
        UiViewport::new(width, height, display_scale).scale()
    }

    #[test]
    fn one_ui_unit_is_one_pixel_at_1080p() {
        assert_eq!(scale_at(1920, 1080, 1.0), 1.0);
    }

    #[test]
    fn the_scale_follows_the_smaller_side_of_a_large_window() {
        assert_eq!(scale_at(2560, 1440, 1.0), 2560.0 / 1920.0);
        assert_eq!(scale_at(3840, 1600, 1.0), 1600.0 / 1080.0);
    }

    #[test]
    fn a_new_window_size_keeps_the_text_scale_of_the_player() {
        let mut viewport = UiViewport {
            text_scale: 1.5,
            ..UiViewport::default()
        };
        viewport.resize(1280, 720, 2.0);
        assert_eq!(
            viewport,
            UiViewport {
                text_scale: 1.5,
                ..UiViewport::new(1280, 720, 2.0)
            }
        );
    }

    #[test]
    fn a_small_window_keeps_three_quarters_of_the_display_scale() {
        assert_eq!(scale_at(1280, 720, 1.0), 0.75);
        assert_eq!(scale_at(640, 360, 1.0), 0.75);
        assert_eq!(scale_at(640, 360, 2.0), 1.5);
    }
}
