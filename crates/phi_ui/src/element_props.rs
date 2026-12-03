use serde::{Deserialize, Serialize};

use crate::{
    BarProps, ButtonProps, ContainerProps, ElementKind, IconProps, LayerProps, SpacerProps,
    TextProps, ToggleProps,
};

/// The properties of an element. The variant gives the kind, so a kind cannot have the properties of another kind.
/// Scripts give it as `{ "kind": "text", "props": { ... } }`, with all the properties of the kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "props", rename_all = "snake_case")]
pub enum ElementProps {
    Layer(LayerProps),
    Row(ContainerProps),
    Column(ContainerProps),
    Text(TextProps),
    Button(ButtonProps),
    Toggle(ToggleProps),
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
            Self::Button(_) => ElementKind::Button,
            Self::Toggle(_) => ElementKind::Toggle,
            Self::Bar(_) => ElementKind::Bar,
            Self::Icon(_) => ElementKind::Icon,
            Self::Spacer(_) => ElementKind::Spacer,
        }
    }
}
