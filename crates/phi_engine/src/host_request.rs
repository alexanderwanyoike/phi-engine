/// What the window host does for the game after an event or a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HostRequest {
    Exit,
    SetTitle(String),
}
