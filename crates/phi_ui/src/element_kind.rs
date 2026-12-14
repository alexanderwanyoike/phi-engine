use std::fmt;

/// The kinds of interface element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementKind {
    Layer,
    Row,
    Column,
    Text,
    Button,
    Toggle,
    Slider,
    Choice,
    Bar,
    Icon,
    Image,
    Spacer,
}

impl ElementKind {
    pub fn can_have_children(self) -> bool {
        matches!(
            self,
            Self::Layer
                | Self::Row
                | Self::Column
                | Self::Button
                | Self::Toggle
                | Self::Slider
                | Self::Choice
        )
    }
}

impl fmt::Display for ElementKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Layer => "layer",
            Self::Row => "row",
            Self::Column => "column",
            Self::Text => "text",
            Self::Button => "button",
            Self::Toggle => "toggle",
            Self::Slider => "slider",
            Self::Choice => "choice",
            Self::Bar => "bar",
            Self::Icon => "icon",
            Self::Image => "image",
            Self::Spacer => "spacer",
        };
        f.write_str(name)
    }
}
