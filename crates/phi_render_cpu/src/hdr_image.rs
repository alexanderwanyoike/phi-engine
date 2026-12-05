use phi_core::Vec3;

use crate::CpuRenderError;

/// Linear-light RGB pixels before tone mapping.
pub(crate) struct HdrImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec3>,
}

impl HdrImage {
    pub fn new(width: u32, height: u32) -> Result<Self, CpuRenderError> {
        let problem = || CpuRenderError::TargetSize { width, height };
        let count = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(problem)?;
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(count).map_err(|_| problem())?;
        pixels.resize(count, Vec3::ZERO);
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn at(&self, x: u32, y: u32) -> Vec3 {
        self.pixels[y as usize * self.width as usize + x as usize]
    }

    pub fn set(&mut self, x: u32, y: u32, color: Vec3) {
        self.pixels[y as usize * self.width as usize + x as usize] = color;
    }

    /// Bilinear sampling at normalized texture coordinates with clamp-to-edge.
    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        let x = (u * self.width as f32 - 0.5).clamp(0.0, (self.width - 1) as f32);
        let y = (v * self.height as f32 - 0.5).clamp(0.0, (self.height - 1) as f32);
        let x0 = x as u32;
        let y0 = y as u32;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        self.at(x0, y0)
            .lerp(self.at(x1, y0), x.fract())
            .lerp(self.at(x0, y1).lerp(self.at(x1, y1), x.fract()), y.fract())
    }

    pub fn uv(&self, x: u32, y: u32) -> (f32, f32) {
        (
            (x as f32 + 0.5) / self.width as f32,
            (y as f32 + 0.5) / self.height as f32,
        )
    }
}
