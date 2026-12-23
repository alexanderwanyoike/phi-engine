use phi_render::WindowSize;

/// The window size and the monitor that the window really has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WindowPlace {
    /// `None` if the window has a size that is not a window size, for example a maximized window.
    pub(crate) size: Option<WindowSize>,
    /// The id of the monitor, if the system gives it.
    pub(crate) monitor: Option<String>,
}
