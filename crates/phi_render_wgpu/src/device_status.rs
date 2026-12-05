use std::sync::{Arc, Mutex};

use crate::RenderError;

enum Problem {
    Lost(String),
    Validation(String),
    Internal(String),
    OutOfMemory(String),
}

#[derive(Clone, Default)]
pub(crate) struct DeviceStatus(Arc<Mutex<Option<Problem>>>);

impl DeviceStatus {
    pub(crate) fn watch(device: &wgpu::Device) -> Self {
        let status = Self::default();
        let lost = status.clone();
        device.set_device_lost_callback(move |reason, message| lost.record_loss(reason, message));
        let errors = status.clone();
        device.on_uncaptured_error(Arc::new(move |error| errors.record_error(error)));
        status
    }

    fn record_loss(&self, reason: wgpu::DeviceLostReason, message: String) {
        let message = if reason == wgpu::DeviceLostReason::Destroyed && message.is_empty() {
            "device was destroyed".to_string()
        } else {
            message
        };
        *self.0.lock().expect("GPU status lock poisoned") = Some(Problem::Lost(message));
    }

    fn record_error(&self, error: wgpu::Error) {
        let mut state = self.0.lock().expect("GPU status lock poisoned");
        if state.is_some() {
            tracing::debug!(%error, "GPU reported another error after failure");
            return;
        }
        let message = error.to_string();
        *state = Some(match error {
            wgpu::Error::Validation { .. } => Problem::Validation(message),
            wgpu::Error::Internal { .. } => Problem::Internal(message),
            wgpu::Error::OutOfMemory { .. } => Problem::OutOfMemory(message),
        });
    }

    pub(crate) fn configure_surface(&self, configure: impl FnOnce()) -> Result<(), RenderError> {
        self.check()?;
        configure();
        self.check().map_err(|error| match error {
            // wgpu also reports backend-specific surface failures as validation errors.
            RenderError::GpuValidation(_) => RenderError::SurfaceConfiguration(Box::new(error)),
            other => other,
        })
    }

    pub(crate) fn check(&self) -> Result<(), RenderError> {
        match &*self.0.lock().expect("GPU status lock poisoned") {
            None => Ok(()),
            Some(Problem::Lost(message)) => Err(RenderError::DeviceLost(message.clone())),
            Some(Problem::Validation(message)) => Err(RenderError::GpuValidation(message.clone())),
            Some(Problem::Internal(message)) => Err(RenderError::GpuInternal(message.clone())),
            Some(Problem::OutOfMemory(message)) => {
                Err(RenderError::GpuOutOfMemory(message.clone()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_configuration_classifies_a_new_validation_error() {
        let status = DeviceStatus::default();
        let result = status.configure_surface(|| {
            status.record_error(wgpu::Error::Validation {
                source: "surface failure".into(),
                description: "unsupported queue family".to_string(),
            });
        });
        assert!(matches!(
            result,
            Err(RenderError::SurfaceConfiguration(error))
            if matches!(error.as_ref(), RenderError::GpuValidation(message) if message == "unsupported queue family")
        ));
    }

    #[test]
    fn surface_configuration_preserves_an_earlier_shader_error() {
        let status = DeviceStatus::default();
        status.record_error(wgpu::Error::Validation {
            source: "shader failure".into(),
            description: "invalid shader".to_string(),
        });
        assert!(matches!(
            status.configure_surface(|| panic!("do not configure a failed device")),
            Err(RenderError::GpuValidation(message)) if message == "invalid shader"
        ));
    }

    #[test]
    fn surface_configuration_preserves_device_loss() {
        let status = DeviceStatus::default();
        let result = status.configure_surface(|| {
            status.record_loss(wgpu::DeviceLostReason::Unknown, "device reset".to_string());
        });
        assert!(
            matches!(result, Err(RenderError::DeviceLost(message)) if message == "device reset")
        );
    }

    #[test]
    fn the_device_loss_callback_reports_a_lost_device() {
        let status = DeviceStatus::default();
        status.record_loss(wgpu::DeviceLostReason::Unknown, "device reset".to_string());
        assert!(
            matches!(status.check(), Err(RenderError::DeviceLost(message)) if message == "device reset")
        );
    }
}
