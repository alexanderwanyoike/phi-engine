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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageSampler {
    pub wrap_u: ImageWrap,
    pub wrap_v: ImageWrap,
    pub min_filter: ImageSampling,
    pub mag_filter: ImageSampling,
    pub mip_filter: ImageSampling,
}
