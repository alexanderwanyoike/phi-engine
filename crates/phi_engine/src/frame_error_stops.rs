#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render_wgpu::RenderError;
#[cfg(all(target_arch = "wasm32", feature = "webgpu"))]
use phi_render_wgpu::SurfaceFrameError;

use crate::host_error::HostError;

/// True when the error of a frame stops the game. The other errors only go to the log.
#[cfg_attr(
    not(all(target_arch = "wasm32", feature = "webgpu")),
    allow(unused_variables)
)]
pub(crate) fn frame_error_stops(error: &HostError, first_frame_submitted: bool) -> bool {
    match error {
        // wgpu reports Lost after the WebGPU canvas rejects configuration.
        #[cfg(all(target_arch = "wasm32", feature = "webgpu"))]
        HostError::Graphics(RenderError::NoSurfaceFrame(SurfaceFrameError::Lost)) => {
            !first_frame_submitted
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
        HostError::Graphics(error) => matches!(
            error,
            RenderError::DeviceLost(_)
                | RenderError::SurfaceConfiguration(_)
                | RenderError::GpuValidation(_)
                | RenderError::GpuInternal(_)
                | RenderError::GpuOutOfMemory(_)
        ),
        #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
        HostError::CpuGraphics(_) => true,
        _ => false,
    }
}
