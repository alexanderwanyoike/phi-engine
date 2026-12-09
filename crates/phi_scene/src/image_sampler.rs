#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageSampling {
    Nearest,
    #[default]
    Linear,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageWrap {
    #[default]
    Clamp,
    Repeat,
    Mirror,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageSampler {
    pub wrap_u: ImageWrap,
    pub wrap_v: ImageWrap,
    pub min_filter: ImageSampling,
    pub mag_filter: ImageSampling,
    pub mip_filter: ImageSampling,
    pub mipmaps: bool,
}

impl Default for ImageSampler {
    fn default() -> Self {
        Self {
            wrap_u: ImageWrap::default(),
            wrap_v: ImageWrap::default(),
            min_filter: ImageSampling::default(),
            mag_filter: ImageSampling::default(),
            mip_filter: ImageSampling::default(),
            mipmaps: true,
        }
    }
}
