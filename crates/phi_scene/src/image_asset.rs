use std::sync::{Arc, Mutex};

use image::{ImageFormat, ImageResult};

use crate::image_mips::make_mips;
use crate::ImageSampler;

/// A decoded RGBA8 image with a portable mip chain. The source bytes allow a renderer that
/// starts after an upload to restore pixels without retaining the expanded image in RAM.
#[derive(Debug)]
pub struct Image {
    width: u32,
    height: u32,
    source: Arc<[u8]>,
    format: ImageFormat,
    mips: Mutex<Option<Arc<[Vec<u8>]>>>,
    pub sampler: ImageSampler,
}

impl Image {
    pub fn decode(bytes: &[u8], format: ImageFormat) -> ImageResult<Self> {
        let pixels = image::load_from_memory_with_format(bytes, format)?.into_rgba8();
        let (width, height) = pixels.dimensions();
        let mips = make_mips(width, height, pixels.into_raw());
        Ok(Self {
            width,
            height,
            source: Arc::from(bytes),
            format,
            mips: Mutex::new(Some(mips.into())),
            sampler: ImageSampler::default(),
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn mips(&self) -> ImageResult<Arc<[Vec<u8>]>> {
        let mut cached = self.mips.lock().expect("image mip cache lock");
        if let Some(mips) = &*cached {
            return Ok(mips.clone());
        }
        let rgba = image::load_from_memory_with_format(&self.source, self.format)?.into_rgba8();
        let mips: Arc<[Vec<u8>]> = make_mips(self.width, self.height, rgba.into_raw()).into();
        *cached = Some(mips.clone());
        Ok(mips)
    }

    pub fn has_cpu_pixels(&self) -> bool {
        self.mips.lock().expect("image mip cache lock").is_some()
    }

    pub fn release_cpu_pixels(&self) {
        self.mips.lock().expect("image mip cache lock").take();
    }
}
