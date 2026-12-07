/// The facts of one button in the last fixed step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ButtonRecord {
    /// The button is down in this fixed step.
    pub down: bool,
    /// This fixed step shows the press.
    pub pressed: bool,
    /// This fixed step shows the release.
    pub released: bool,
    /// The fixed step that showed the last press, or `None` if no step showed a press.
    pub pressed_step: Option<u64>,
    /// The fixed step that showed the last release, or `None` if no step showed a release.
    pub released_step: Option<u64>,
}
