/// A headless frame in RGBA8 bytes, row by row.
pub struct Picture {
    pub width: u32,
    pub pixels: Vec<u8>,
}

impl Picture {
    pub fn rgb(&self, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]]
    }
}
