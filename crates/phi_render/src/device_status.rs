use std::sync::{Arc, Mutex};

use crate::RenderError;

#[derive(Debug, Clone)]
enum Problem {
    Lost(String),
    Error(String),
}

pub(crate) struct DeviceStatus(Arc<Mutex<Option<Problem>>>);

impl DeviceStatus {
    pub(crate) fn watch(device: &wgpu::Device) -> Self {
        let state = Arc::new(Mutex::new(None));
        let lost = Arc::clone(&state);
        device.set_device_lost_callback(move |reason, message| {
            if reason == wgpu::DeviceLostReason::Unknown {
                *lost.lock().expect("GPU status lock poisoned") = Some(Problem::Lost(message));
            }
        });
        let errors = Arc::clone(&state);
        device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            let mut state = errors.lock().expect("GPU status lock poisoned");
            if state.is_none() {
                *state = Some(Problem::Error(error.to_string()));
            }
        }));
        Self(state)
    }

    pub(crate) fn check(&self) -> Result<(), RenderError> {
        match &*self.0.lock().expect("GPU status lock poisoned") {
            None => Ok(()),
            Some(Problem::Lost(message)) => Err(RenderError::DeviceLost(message.clone())),
            Some(Problem::Error(message)) => Err(RenderError::DeviceFailure(message.clone())),
        }
    }
}
