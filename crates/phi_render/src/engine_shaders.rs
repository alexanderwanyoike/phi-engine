use crate::{RenderError, RenderLevel};

pub(crate) struct EngineShaders {
    pub(crate) bloom: &'static str,
    pub(crate) grid: &'static str,
    pub(crate) pbr3d: &'static str,
    pub(crate) postprocess: &'static str,
    pub(crate) sky3d: &'static str,
    pub(crate) sprite2d: &'static str,
    pub(crate) ui_shapes: &'static str,
}

impl EngineShaders {
    const FULL: Self = Self {
        bloom: include_str!(concat!(env!("OUT_DIR"), "/bloom-full.wgsl")),
        grid: include_str!(concat!(env!("OUT_DIR"), "/grid-full.wgsl")),
        pbr3d: include_str!(concat!(env!("OUT_DIR"), "/pbr3d-full.wgsl")),
        postprocess: include_str!(concat!(env!("OUT_DIR"), "/postprocess-full.wgsl")),
        sky3d: include_str!(concat!(env!("OUT_DIR"), "/sky3d-full.wgsl")),
        sprite2d: include_str!(concat!(env!("OUT_DIR"), "/sprite2d-full.wgsl")),
        ui_shapes: include_str!(concat!(env!("OUT_DIR"), "/ui_shapes-full.wgsl")),
    };
    pub(crate) const STANDARD: Self = Self {
        bloom: include_str!(concat!(env!("OUT_DIR"), "/bloom-standard.wgsl")),
        grid: include_str!(concat!(env!("OUT_DIR"), "/grid-standard.wgsl")),
        pbr3d: include_str!(concat!(env!("OUT_DIR"), "/pbr3d-standard.wgsl")),
        postprocess: include_str!(concat!(env!("OUT_DIR"), "/postprocess-standard.wgsl")),
        sky3d: include_str!(concat!(env!("OUT_DIR"), "/sky3d-standard.wgsl")),
        sprite2d: include_str!(concat!(env!("OUT_DIR"), "/sprite2d-standard.wgsl")),
        ui_shapes: include_str!(concat!(env!("OUT_DIR"), "/ui_shapes-standard.wgsl")),
    };
    pub(crate) fn for_level(level: RenderLevel) -> Result<Self, RenderError> {
        match level {
            RenderLevel::Full => Ok(Self::FULL),
            RenderLevel::Standard => Ok(Self::STANDARD),
            RenderLevel::Basic => Err(RenderError::BasicNotAvailable),
        }
    }
}
