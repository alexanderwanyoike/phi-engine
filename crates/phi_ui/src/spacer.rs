/// Empty space in a row or a column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spacer {
    /// A length in UI units along the direction of the parent.
    Fixed(f32),
    /// Takes the free space of the parent.
    Grow,
}
