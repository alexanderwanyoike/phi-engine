use crate::SurfaceFrameError;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("primary GPU backend failed: {primary}; OpenGL failed: {standard}")]
    BackendFallback {
        primary: Box<RenderError>,
        standard: Box<RenderError>,
    },
    #[error("GPU device lost: {0}")]
    DeviceLost(String),
    #[error("GPU device error: {0}")]
    DeviceFailure(String),
    #[error("the Basic CPU renderer is not available yet")]
    BasicNotAvailable,
    #[error("no compatible GPU adapter found")]
    NoAdapter,
    #[error("failed to request GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[error("the window surface gave no frame: {0}")]
    NoSurfaceFrame(#[from] SurfaceFrameError),
    #[error("failed to create surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("the GPU adapter cannot draw to the window surface")]
    UnsupportedSurface,
    #[error("failed to save image: {0}")]
    Image(#[from] image::ImageError),
    #[error("GPU readback failed")]
    ReadbackFailed,
    #[error("the GPU did not finish the work: {0}")]
    Poll(#[from] wgpu::PollError),
    #[error("cannot read the mapped GPU buffer: {0}")]
    MapRange(#[from] wgpu::MapRangeError),
    #[error("the GPU readback needs a frame with 8-bit RGBA or BGRA pixels, not {0:?}")]
    ReadbackFormat(wgpu::TextureFormat),
}
