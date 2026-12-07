use serde::Serialize;

/// The facts of one button in one phase. `down`, `pressed` and `released` follow the fixed steps
/// in the fixed step phase and the frames in the frame phase. The press and release steps are
/// always fixed steps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ButtonRecord {
    /// The button is down in this fixed step or frame.
    pub down: bool,
    /// This fixed step or frame shows the press.
    pub pressed: bool,
    /// This fixed step or frame shows the release.
    pub released: bool,
    /// The fixed step that showed the last press, or `None` if no step showed a press.
    pub pressed_step: Option<u64>,
    /// The fixed step that showed the last release, or `None` if no step showed a release.
    pub released_step: Option<u64>,
}
