use crate::surface_frame_error::SurfaceFrameError;

/// The frame that the window surface gives, or the reason that it gives no frame.
pub(crate) fn surface_frame(
    status: wgpu::CurrentSurfaceTexture,
) -> Result<wgpu::SurfaceTexture, SurfaceFrameError> {
    use wgpu::CurrentSurfaceTexture as Status;
    match status {
        Status::Success(frame) | Status::Suboptimal(frame) => Ok(frame),
        Status::Timeout => Err(SurfaceFrameError::Timeout),
        Status::Occluded => Err(SurfaceFrameError::Occluded),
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
}
