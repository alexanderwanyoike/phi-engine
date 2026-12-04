use crate::host_error::HostError;
use crate::host_listener::HostListener;

/// A desktop window that cannot go on stops the program with the error.
pub(crate) struct DesktopListener;

impl HostListener for DesktopListener {
    fn started(&mut self) {}

    fn failed(&mut self, error: HostError) {
        panic!("{error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_graphics_error_returns_to_the_desktop_caller() {
        let mut listener = DesktopListener::default();
        listener.failed(HostError::Graphics(phi_render::RenderError::NoAdapter));
        assert!(matches!(
            listener.result(),
            Err(HostError::Graphics(phi_render::RenderError::NoAdapter))
        ));
    }
}
