use phi_core::Color;
use serde::{Deserialize, Serialize};

/// An interface colour in sRGB, as in CSS. Each channel is from 0 to 1.
/// Scripts give it as `[r, g, b, a]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f32; 4]", into = "[f32; 4]")]
pub struct UiColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl UiColor {
    /// An opaque colour from a CSS hex value, such as `0x15191B`.
    pub const fn hex(rgb: u32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
            g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
            b: (rgb & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }

    /// The colour in linear values, for a shader that writes to an sRGB picture. Alpha does not change.
    pub fn to_linear(self) -> [f32; 4] {
        Color::from_srgba(self.r, self.g, self.b, self.a).to_array()
    }

    /// The WCAG 2 contrast ratio of two colours, from 1 to 21. The alpha channels are not used.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let (a, b) = (self.relative_luminance(), other.relative_luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// This colour drawn with its alpha over the opaque colour `back`, as the renderers blend it:
    /// in linear values. The result is opaque.
    pub(crate) fn over(self, back: Self) -> Self {
        let (front, under) = (self.to_linear(), back.to_linear());
        let blend = |channel: usize| {
            linear_to_srgb(front[channel] * self.a + under[channel] * (1.0 - self.a))
        };
        Self {
            r: blend(0),
            g: blend(1),
            b: blend(2),
            a: 1.0,
        }
    }

    fn relative_luminance(self) -> f32 {
        let [r, g, b, _] = self.to_linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
}

/// The inverse of the sRGB transfer function of `phi_core::Color::from_srgba`.
fn linear_to_srgb(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

impl From<[f32; 4]> for UiColor {
    fn from([r, g, b, a]: [f32; 4]) -> Self {
        Self { r, g, b, a }
    }
}

impl From<UiColor> for [f32; 4] {
    fn from(color: UiColor) -> Self {
        [color.r, color.g, color.b, color.a]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rounded_ratio(a: u32, b: u32) -> f32 {
        (UiColor::hex(a).contrast_ratio(UiColor::hex(b)) * 10.0).round() / 10.0
    }

    #[test]
    fn the_contrast_ratio_follows_wcag() {
        assert_eq!(rounded_ratio(0xFFFFFF, 0x000000), 21.0);
        assert_eq!(rounded_ratio(0x777777, 0x777777), 1.0);
    }

    #[test]
    fn the_default_colours_have_the_contrast_of_the_design() {
        assert_eq!(rounded_ratio(0xF2EEE6, 0x15191B), 15.3);
        assert_eq!(rounded_ratio(0x15191B, 0xB9C2BC), 9.7);
        assert_eq!(rounded_ratio(0xF2C46B, 0x15191B), 10.9);
    }
}
