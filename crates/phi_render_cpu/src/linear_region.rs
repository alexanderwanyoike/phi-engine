use std::sync::Arc;

use phi_core::{Vec3, Vec4};
use phi_scene::{ImageFilter, ImageRegion};
use tiny_skia::{ColorU8, Pixmap, Point};

use crate::CpuRenderError;

pub(crate) struct LinearRegion {
    pub alpha: Pixmap,
    source: Arc<[Vec<u8>]>,
    image_width: u32,
    region: ImageRegion,
    linear: [f32; 256],
}

impl LinearRegion {
    pub fn new(
        source: Arc<[Vec<u8>]>,
        image_width: u32,
        region: ImageRegion,
    ) -> Result<Self, CpuRenderError> {
        let ImageRegion {
            x,
            y,
            width,
            height,
        } = region;
        let mut alpha =
            Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })?;
        for (index, pixel) in alpha.pixels_mut().iter_mut().enumerate() {
            let row = index / width as usize + y as usize;
            let col = index % width as usize + x as usize;
            let a = source[0][(row * image_width as usize + col) * 4 + 3];
            *pixel = ColorU8::from_rgba(a, a, a, 255).premultiply();
        }
        let linear = std::array::from_fn(|i| {
            let s = i as f32 / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        Ok(Self {
            alpha,
            source,
            image_width,
            region,
            linear,
        })
    }

    pub fn rgb(&self, point: Point, filter: ImageFilter) -> Vec3 {
        self.rgba(point, filter).truncate()
    }

    pub fn rgba(&self, point: Point, filter: ImageFilter) -> Vec4 {
        let (w, h) = (self.region.width, self.region.height);
        match filter {
            ImageFilter::Pixelated => {
                let x = (point.x.floor() as u32).min(w - 1);
                let y = (point.y.floor() as u32).min(h - 1);
                self.texel(x, y)
            }
            ImageFilter::Smooth => {
                // Match the half-texel centers and edge padding of the image pattern.
                let x = point.x.clamp(0.5, w as f32 - 0.5) - 0.5;
                let y = point.y.clamp(0.5, h as f32 - 0.5) - 0.5;
                let (x0, y0) = (x as u32, y as u32);
                let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
                let upper = self.texel(x0, y0).lerp(self.texel(x1, y0), x.fract());
                let lower = self.texel(x0, y1).lerp(self.texel(x1, y1), x.fract());
                upper.lerp(lower, y.fract())
            }
        }
    }

    fn texel(&self, x: u32, y: u32) -> Vec4 {
        let offset = (((self.region.y + y) as usize) * self.image_width as usize
            + (self.region.x + x) as usize)
            * 4;
        let rgba = &self.source[0][offset..offset + 4];
        Vec4::new(
            self.linear[rgba[0] as usize],
            self.linear[rgba[1] as usize],
            self.linear[rgba[2] as usize],
            f32::from(rgba[3]) / 255.0,
        )
    }
}
