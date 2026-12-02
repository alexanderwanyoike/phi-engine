/// An interface colour in sRGB, as in CSS. Each channel is from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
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
}

impl UiColor {
    /// The WCAG 2 contrast ratio of two colours, from 1 to 21. The alpha channels are not used.
    pub fn contrast_ratio(self, _other: Self) -> f32 {
        1.0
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
