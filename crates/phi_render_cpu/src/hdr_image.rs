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

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), CpuRenderError> {
        if self.width == width && self.height == height {
            return Ok(());
        }
        let problem = || CpuRenderError::TargetSize { width, height };
        let count = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(problem)?;
        self.pixels.clear();
        self.pixels
            .try_reserve_exact(count)
            .map_err(|_| problem())?;
        self.pixels.resize(count, Vec3::ZERO);
        self.width = width;
        self.height = height;
        Ok(())
    }

    #[inline(always)]
    pub fn at(&self, x: u32, y: u32) -> Vec3 {
        self.pixels[y as usize * self.width as usize + x as usize]
    }

    #[inline(always)]
    pub fn set(&mut self, x: u32, y: u32, color: Vec3) {
        self.pixels[y as usize * self.width as usize + x as usize] = color;
    }

    /// Bilinear sampling at normalized texture coordinates with clamp-to-edge.
    #[inline(always)]
    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        let w = self.width as usize;
        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        let x = (u * self.width as f32 - 0.5).clamp(0.0, max_x);
        let y = (v * self.height as f32 - 0.5).clamp(0.0, max_y);
        let x0 = x as usize;
        let y0 = y as usize;
        let x1 = (x0 + 1).min(w - 1);
        let y1 = (y0 + 1).min(self.height as usize - 1);
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let row0 = y0 * w;
        let row1 = y1 * w;
        let top = self.pixels[row0 + x0].lerp(self.pixels[row0 + x1], fx);
        let bottom = self.pixels[row1 + x0].lerp(self.pixels[row1 + x1], fx);
        top.lerp(bottom, fy)
    }
}
