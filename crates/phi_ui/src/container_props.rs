use crate::{Align, UiColor};

/// The properties of a row or a column. Lengths are in UI units.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContainerProps {
    pub gap: f32,
    pub padding: f32,
    pub align: Align,
    /// Moves children to a new line when they do not fit.
    pub wrap: bool,
    pub background: Option<UiColor>,
    pub corner_radius: f32,
}
