/// The kinds of interface element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementKind {
    Layer,
    Row,
    Column,
    Text,
    Bar,
    Icon,
    Spacer,
}

impl ElementKind {
    pub fn can_have_children(self) -> bool {
        matches!(self, Self::Layer | Self::Row | Self::Column)
    }
}
