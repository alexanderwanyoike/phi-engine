/// The part of a control under the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlPart {
    /// Any part that has no action of its own, such as the label.
    Body,
    /// The track of a slider, where a press or a drag sets the value.
    Track,
    /// The left arrow of a choice and its gap.
    Previous,
    /// The right arrow of a choice and its gap.
    Next,
}
