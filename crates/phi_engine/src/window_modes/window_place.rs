use phi_render::WindowSize;

/// The size and the monitor that the window really has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WindowPlace {
    pub(crate) size: WindowSize,
    /// The id of the monitor, if the system gives it.
    pub(crate) monitor: Option<String>,
}
