#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render_wgpu::{RenderError, SurfaceFrameError};

use crate::host_error::HostError;

/// True when the error of a frame stops the game. The other errors only go to the log.
///
/// Before the first frame, an error other than a surface that gives no frame for a moment
/// stops the game, because none of them ends by itself, and a page would wait with no end.
pub(crate) fn frame_error_stops(error: &HostError, first_frame_submitted: bool) -> bool {
    match error {
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
        HostError::Graphics(RenderError::NoSurfaceFrame(SurfaceFrameError::Lost)) => {
            // wgpu reports Lost after the WebGPU canvas rejects configuration.
            cfg!(all(target_arch = "wasm32", feature = "webgpu")) && !first_frame_submitted
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
        HostError::Graphics(RenderError::NoSurfaceFrame(
            SurfaceFrameError::Timeout | SurfaceFrameError::Outdated,
        )) => false,
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
        HostError::Graphics(error) => {
            !first_frame_submitted
                || matches!(
                    error,
                    RenderError::DeviceLost(_)
                        | RenderError::SurfaceConfiguration(_)
                        | RenderError::GpuValidation(_)
                        | RenderError::GpuInternal(_)
                        | RenderError::GpuOutOfMemory(_)
                        | RenderError::RenderTextureSize { .. }
                )
        }
        #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
        HostError::CpuGraphics(_) => true,
        _ => !first_frame_submitted,
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use phi_render_wgpu::{RenderError, SurfaceFrameError};

    use super::*;

    fn stops(error: RenderError, first_frame_submitted: bool) -> bool {
        frame_error_stops(&HostError::Graphics(error), first_frame_submitted)
    }

    fn too_large() -> RenderError {
        RenderError::RenderTextureSize {
            name: "feed".to_owned(),
            width: 32768,
            height: 32768,
            max: 8192,
        }
    }

    #[test]
    fn a_render_texture_above_the_limit_stops_the_game_before_and_after_the_first_frame() {
        assert!(stops(too_large(), false));
        assert!(stops(too_large(), true));
    }

    #[test]
    fn an_error_before_the_first_frame_stops_the_game_and_after_it_only_logs() {
        assert!(stops(RenderError::UnknownRenderTexture(3), false));
        assert!(!stops(RenderError::UnknownRenderTexture(3), true));
    }

    #[test]
    fn a_surface_that_gives_no_frame_for_a_moment_does_not_stop_the_game() {
        for error in [
            SurfaceFrameError::Timeout,
            SurfaceFrameError::Outdated,
            SurfaceFrameError::Lost,
        ] {
            assert!(!stops(RenderError::NoSurfaceFrame(error), false), "{error}");
            assert!(!stops(RenderError::NoSurfaceFrame(error), true), "{error}");
        }
    }
}
