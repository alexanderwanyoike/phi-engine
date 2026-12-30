use crate::SurfaceFrameError;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error(
        "render texture {name:?} in phi.toml has size {width} by {height}, but this GPU permits at \
         most {max} pixels on each axis"
    )]
    RenderTextureSize {
        name: String,
        width: u32,
        height: u32,
        max: u32,
    },
    #[error("render texture ID {0} is not in this frame")]
    UnknownRenderTexture(u16),
    #[error("primary GPU backend failed: {primary}; OpenGL failed: {standard}")]
    BackendFallback {
        primary: Box<RenderError>,
        standard: Box<RenderError>,
    },
    #[error("GPU device lost: {0}")]
    DeviceLost(String),
    #[error("GPU validation error: {0}")]
    GpuValidation(String),
    #[error("internal GPU error: {0}")]
    GpuInternal(String),
    #[error("GPU is out of memory: {0}")]
    GpuOutOfMemory(String),
    #[error("the wgpu renderer cannot draw the Basic level")]
    BasicNotAvailable,
    #[error("no compatible GPU adapter found")]
    NoAdapter,
    #[error("failed to request GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[error("the window surface gave no frame: {0}")]
    NoSurfaceFrame(#[from] SurfaceFrameError),
    #[error("failed to create surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("failed to configure the window surface: {0}")]
    SurfaceConfiguration(#[source] Box<RenderError>),
    #[error("the GPU adapter cannot draw to the window surface")]
    UnsupportedSurface,
    #[error("failed to save image: {0}")]
    Image(#[from] image::ImageError),
    #[error("cannot restore the pixels of image {handle}: {source}")]
    AssetImage {
        handle: u32,
        #[source]
        source: image::ImageError,
    },
    #[error("GPU readback failed")]
    ReadbackFailed,
    #[error("the GPU did not finish the work: {0}")]
    Poll(#[from] wgpu::PollError),
    #[error("cannot read the mapped GPU buffer: {0}")]
    MapRange(#[from] wgpu::MapRangeError),
    #[error("the GPU readback needs a frame with 8-bit RGBA or BGRA pixels, not {0:?}")]
    ReadbackFormat(wgpu::TextureFormat),
}

impl RenderError {
    /// Whether the failure means that another graphics backend can be used.
    pub fn can_fallback_to_cpu(&self) -> bool {
        match self {
            Self::BackendFallback { primary, standard } => {
                primary.can_fallback_to_cpu() && standard.can_fallback_to_cpu()
            }
            Self::DeviceLost(_)
            | Self::GpuInternal(_)
            | Self::GpuOutOfMemory(_)
            | Self::BasicNotAvailable
            | Self::NoAdapter
            | Self::RequestDevice(_)
            | Self::CreateSurface(_)
            | Self::SurfaceConfiguration(_)
            | Self::UnsupportedSurface => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_backends_below_standard_limits_can_fall_back_to_basic() {
        let limits = wgpu::Limits {
            max_color_attachments: 1,
            ..wgpu::Limits::downlevel_webgl2_defaults()
        };
        let standard =
            super::super::gpu::required_limits(phi_render::RenderLevel::Standard, limits.clone())
                .unwrap();
        assert!(!standard.check_limits(&limits));

        let unsupported =
            super::super::gpu::required_limits(phi_render::RenderLevel::Basic, limits).unwrap_err();
        assert!(unsupported.can_fallback_to_cpu());
        let both = RenderError::BackendFallback {
            primary: Box::new(unsupported),
            standard: Box::new(RenderError::NoAdapter),
        };
        assert!(both.can_fallback_to_cpu());
    }

    #[test]
    fn only_backend_failures_can_fall_back_to_basic() {
        let lost = RenderError::DeviceLost("lost device".to_owned());
        let unavailable = RenderError::NoAdapter;
        assert!(lost.can_fallback_to_cpu());
        assert!(unavailable.can_fallback_to_cpu());
        let both = RenderError::BackendFallback {
            primary: Box::new(unavailable),
            standard: Box::new(lost),
        };
        assert!(both.can_fallback_to_cpu());

        let invalid = RenderError::GpuValidation("invalid shader".to_owned());
        assert!(!invalid.can_fallback_to_cpu());
        let mixed = RenderError::BackendFallback {
            primary: Box::new(RenderError::NoAdapter),
            standard: Box::new(invalid),
        };
        assert!(!mixed.can_fallback_to_cpu());
    }

    #[test]
    fn a_render_texture_above_the_limit_names_the_file_the_size_and_the_limit() {
        let error = RenderError::RenderTextureSize {
            name: "feed".to_owned(),
            width: 32768,
            height: 16384,
            max: 8192,
        };

        assert_eq!(
            error.to_string(),
            "render texture \"feed\" in phi.toml has size 32768 by 16384, but this GPU permits at \
             most 8192 pixels on each axis"
        );
    }
}
