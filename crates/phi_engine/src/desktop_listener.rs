use crate::host_error::HostError;
use crate::host_listener::HostListener;

/// The desktop event loop returns its failure to the caller.
#[derive(Default)]
pub(crate) struct DesktopListener {
    error: Option<HostError>,
}

impl DesktopListener {
    pub(crate) fn result(self) -> Result<(), HostError> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl HostListener for DesktopListener {
    fn started(&mut self) {}

    fn failed(&mut self, error: HostError) {
        self.error = Some(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_graphics_error_returns_to_the_desktop_caller() {
        let mut listener = DesktopListener::default();
        listener.failed(HostError::Graphics(phi_render_wgpu::RenderError::NoAdapter));
        assert!(matches!(
            listener.result(),
            Err(HostError::Graphics(phi_render_wgpu::RenderError::NoAdapter))
        ));
    }
}
