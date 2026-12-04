use std::future::Future;

use crate::RenderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GpuBackend {
    Primary,
    OpenGl,
}

impl GpuBackend {
    pub(crate) fn can_fallback_after_failure(self, error: &RenderError, allow_gl: bool) -> bool {
        self == Self::Primary
            && allow_gl
            && matches!(
                error,
                RenderError::DeviceLost(_)
                    | RenderError::GpuInternal(_)
                    | RenderError::GpuOutOfMemory(_)
                    | RenderError::SurfaceConfiguration(_)
            )
    }

    pub(crate) fn mask(self) -> wgpu::Backends {
        let mask = match self {
            Self::Primary => wgpu::Backends::VULKAN | wgpu::Backends::METAL | wgpu::Backends::DX12,
            Self::OpenGl => wgpu::Backends::GL,
        };
        mask & wgpu::Backends::from_env().unwrap_or_else(wgpu::Backends::all)
    }
}

// Godot 4.4 falls back from a RenderingDevice backend to its OpenGL Compatibility renderer.
// See THIRD_PARTY.md.
pub(crate) async fn try_backends<T, F, Fut>(allow_gl: bool, mut start: F) -> Result<T, RenderError>
where
    F: FnMut(GpuBackend) -> Fut,
    Fut: Future<Output = Result<T, RenderError>>,
{
    match start(GpuBackend::Primary).await {
        Ok(renderer) => Ok(renderer),
        Err(primary) if allow_gl && !matches!(primary, RenderError::GpuValidation(_)) => {
            tracing::warn!(%primary, "Primary rendering backend failed; trying OpenGL");
            start(GpuBackend::OpenGl)
                .await
                .map_err(|standard| RenderError::BackendFallback {
                    primary: Box::new(primary),
                    standard: Box::new(standard),
                })
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RenderError;

    #[test]
    fn a_failed_primary_backend_tries_opengl() {
        let mut attempts = Vec::new();
        let result = pollster::block_on(try_backends(true, |backend| {
            attempts.push(backend);
            std::future::ready(match backend {
                GpuBackend::Primary => Err(RenderError::NoAdapter),
                GpuBackend::OpenGl => Ok(backend),
            })
        }));
        assert_eq!(result.unwrap(), GpuBackend::OpenGl);
        assert_eq!(attempts, [GpuBackend::Primary, GpuBackend::OpenGl]);
    }

    #[test]
    fn a_lost_primary_device_tries_opengl() {
        let result = pollster::block_on(try_backends(true, |backend| {
            std::future::ready(match backend {
                GpuBackend::Primary => Err(RenderError::DeviceLost("driver reset".to_string())),
                GpuBackend::OpenGl => Ok(backend),
            })
        }));
        assert_eq!(result.unwrap(), GpuBackend::OpenGl);
    }

    #[test]
    fn failure_of_both_backends_gives_both_errors() {
        let result = pollster::block_on(try_backends(true, |backend| {
            std::future::ready(Err::<(), _>(match backend {
                GpuBackend::Primary => RenderError::NoAdapter,
                GpuBackend::OpenGl => RenderError::DeviceLost("OpenGL reset".to_string()),
            }))
        }));
        assert!(
            matches!(result, Err(RenderError::BackendFallback { primary, standard })
            if matches!(*primary, RenderError::NoAdapter) && matches!(*standard, RenderError::DeviceLost(_)))
        );
    }

    #[test]
    fn a_surface_configuration_failure_tries_opengl() {
        let result = pollster::block_on(try_backends(true, |backend| {
            std::future::ready(match backend {
                GpuBackend::Primary => Err(RenderError::SurfaceConfiguration(Box::new(
                    RenderError::GpuValidation("unsupported queue family".to_string()),
                ))),
                GpuBackend::OpenGl => Ok(backend),
            })
        }));
        assert_eq!(result.unwrap(), GpuBackend::OpenGl);
    }

    #[test]
    fn a_validation_error_is_not_a_backend_failure() {
        let mut attempts = Vec::new();
        let result = pollster::block_on(try_backends(true, |backend| {
            attempts.push(backend);
            std::future::ready(Err::<(), _>(RenderError::GpuValidation(
                "invalid shader".to_string(),
            )))
        }));
        assert!(matches!(result, Err(RenderError::GpuValidation(_))));
        assert_eq!(attempts, [GpuBackend::Primary]);
    }

    #[test]
    fn a_lost_primary_device_can_try_opengl() {
        let lost = RenderError::DeviceLost("device reset".to_string());
        assert!(GpuBackend::Primary.can_fallback_after_failure(&lost, true));
        assert!(!GpuBackend::Primary.can_fallback_after_failure(&lost, false));
        assert!(!GpuBackend::OpenGl.can_fallback_after_failure(&lost, true));
        assert!(!GpuBackend::Primary.can_fallback_after_failure(
            &RenderError::GpuValidation("bad shader".to_string()),
            true
        ));
    }

    #[test]
    fn a_surface_failure_after_device_start_can_try_opengl() {
        let surface = RenderError::SurfaceConfiguration(Box::new(RenderError::GpuValidation(
            "unsupported queue family".to_string(),
        )));
        assert!(GpuBackend::Primary.can_fallback_after_failure(&surface, true));
        assert!(!GpuBackend::Primary.can_fallback_after_failure(&surface, false));
        assert!(!GpuBackend::OpenGl.can_fallback_after_failure(&surface, true));
    }

    #[test]
    fn a_driver_error_or_exhausted_gpu_memory_can_try_opengl() {
        let errors = [
            RenderError::GpuInternal("driver failure".to_string()),
            RenderError::GpuOutOfMemory("video memory exhausted".to_string()),
        ];
        for error in errors {
            assert!(
                GpuBackend::Primary.can_fallback_after_failure(&error, true),
                "{error}"
            );
            assert!(!GpuBackend::Primary.can_fallback_after_failure(&error, false));
            assert!(!GpuBackend::OpenGl.can_fallback_after_failure(&error, true));
        }
    }

    #[test]
    fn macos_does_not_try_opengl() {
        let mut attempts = Vec::new();
        let result = pollster::block_on(try_backends(false, |backend| {
            attempts.push(backend);
            std::future::ready(Err::<(), _>(RenderError::NoAdapter))
        }));
        assert!(result.is_err());
        assert_eq!(attempts, [GpuBackend::Primary]);
    }
}
