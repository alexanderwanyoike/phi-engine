/// How the window system shows the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShownWindow<M> {
    Windowed,
    Borderless,
    /// Exclusive fullscreen at this video mode.
    Exclusive(M),
}
