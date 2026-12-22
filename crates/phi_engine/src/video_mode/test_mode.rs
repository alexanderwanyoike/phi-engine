use winit::dpi::PhysicalSize;

use super::VideoMode;

/// A video mode with no system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mode {
    width: u32,
    height: u32,
    millihertz: u32,
    bits: u16,
}

impl VideoMode for Mode {
    fn size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(self.width, self.height)
    }

    fn refresh_rate_millihertz(&self) -> u32 {
        self.millihertz
    }

    fn bit_depth(&self) -> u16 {
        self.bits
    }
}

pub(crate) const fn mode(width: u32, height: u32, millihertz: u32, bits: u16) -> Mode {
    Mode {
        width,
        height,
        millihertz,
        bits,
    }
}
