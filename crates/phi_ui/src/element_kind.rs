use std::fmt;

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

impl fmt::Display for ElementKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Layer => "layer",
            Self::Row => "row",
            Self::Column => "column",
            Self::Text => "text",
            Self::Bar => "bar",
            Self::Icon => "icon",
            Self::Spacer => "spacer",
        };
        f.write_str(name)
    }
}
