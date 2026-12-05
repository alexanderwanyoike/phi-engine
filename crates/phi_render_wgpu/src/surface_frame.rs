use crate::surface_frame_error::SurfaceFrameError;

/// The frame that the window surface gives, `None` when the window cannot be seen, or the
/// reason that it gives no frame.
pub(crate) fn surface_frame(
    status: wgpu::CurrentSurfaceTexture,
) -> Result<Option<wgpu::SurfaceTexture>, SurfaceFrameError> {
    use wgpu::CurrentSurfaceTexture as Status;
    match status {
        Status::Success(frame) | Status::Suboptimal(frame) => Ok(Some(frame)),
        Status::Occluded => Ok(None),
        Status::Timeout => Err(SurfaceFrameError::Timeout),
        Status::Outdated => Err(SurfaceFrameError::Outdated),
        Status::Lost => Err(SurfaceFrameError::Lost),
        Status::Validation => Err(SurfaceFrameError::Validation),
    }
}

#[cfg(test)]
mod tests {
    use super::surface_frame;
    use crate::surface_frame_error::SurfaceFrameError;

    #[test]
    fn a_lost_surface_gives_no_frame_and_says_why() {
        let result = surface_frame(wgpu::CurrentSurfaceTexture::Lost);

        assert_eq!(result.err(), Some(SurfaceFrameError::Lost));
    }

    #[test]
    fn a_window_that_cannot_be_seen_skips_the_frame_without_an_error() {
        // wgpu 30 on Metal gives Occluded at once for a hidden window. wgpu 23 waited.
        let result = surface_frame(wgpu::CurrentSurfaceTexture::Occluded);

        assert!(
            matches!(result, Ok(None)),
            "an error or a frame for a hidden window"
        );
    }
}
