use crate::{BarProps, ContainerProps, ElementKind, IconProps, LayerProps, SpacerProps, TextProps};

/// The properties of an element. The variant gives the kind, so a kind cannot have the properties of another kind.
#[derive(Debug, Clone, PartialEq)]
pub enum ElementProps {
    Layer(LayerProps),
    Row(ContainerProps),
    Column(ContainerProps),
    Text(TextProps),
    Bar(BarProps),
    Icon(IconProps),
    Spacer(SpacerProps),
}

impl ElementProps {
    pub fn kind(&self) -> ElementKind {
        match self {
            Self::Layer(_) => ElementKind::Layer,
            Self::Row(_) => ElementKind::Row,
            Self::Column(_) => ElementKind::Column,
            Self::Text(_) => ElementKind::Text,
            Self::Bar(_) => ElementKind::Bar,
            Self::Icon(_) => ElementKind::Icon,
            Self::Spacer(_) => ElementKind::Spacer,
        }
    }
}
