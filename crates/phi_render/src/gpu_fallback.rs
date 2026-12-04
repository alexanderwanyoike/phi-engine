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
