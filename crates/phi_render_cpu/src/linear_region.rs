use phi_scene::ImageRegion;
use tiny_skia::{ColorU8, Pixmap, PremultipliedColorU8};

use crate::CpuRenderError;

pub(crate) struct LinearRegion {
    pub upper: Pixmap,
    pub lower: Pixmap,
    pub alpha: Option<Pixmap>,
}

impl LinearRegion {
    pub fn new(rgba: &[u8], image_width: u32, region: ImageRegion) -> Result<Self, CpuRenderError> {
        let ImageRegion {
            x,
            y,
            width,
            height,
        } = region;
        let offset = |index: usize| {
            let row = index / width as usize + y as usize;
            let col = index % width as usize + x as usize;
            (row * image_width as usize + col) * 4
        };
        let allocate =
            || Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height });
        let mut upper = allocate()?;
        let mut lower = allocate()?;
        let count = upper.pixels().len();
        let mut alpha = (0..count)
            .any(|i| rgba[offset(i) + 3] != 255)
            .then(allocate)
            .transpose()?;
        let linear: [u16; 256] = std::array::from_fn(|i| {
            let s = i as f32 / 255.0;
            let light = if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            };
            (light * 65535.0).round() as u16
        });

        // tiny-skia patterns sample eight-bit premultiplied pixels. Opaque planes retain
        // the linear RGB precision and keep straight alpha separate, as on the GPU.
        for index in 0..count {
            let source = offset(index);
            let [r, g, b] = [rgba[source], rgba[source + 1], rgba[source + 2]]
                .map(|byte| linear[byte as usize]);
            upper.pixels_mut()[index] = opaque((r >> 8) as u8, (g >> 8) as u8, (b >> 8) as u8);
            lower.pixels_mut()[index] = opaque(r as u8, g as u8, b as u8);
            if let Some(alpha) = &mut alpha {
                let a = rgba[source + 3];
                alpha.pixels_mut()[index] = opaque(a, a, a);
            }
        }
        Ok(Self {
            upper,
            lower,
            alpha,
        })
    }
}

fn opaque(r: u8, g: u8, b: u8) -> PremultipliedColorU8 {
    ColorU8::from_rgba(r, g, b, 255).premultiply()
}
