/// The phase that reads the input. Each phase has its own view of the buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputPhase {
    /// A fixed step (`onFixedUpdate`). The buttons follow the fixed steps.
    FixedStep,
    /// A frame (`onUpdate`). The buttons follow the frames.
    Frame,
}
