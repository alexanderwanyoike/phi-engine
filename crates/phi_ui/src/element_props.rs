use serde::{Deserialize, Serialize};

use crate::{
    BarProps, ButtonProps, ChoiceProps, ContainerProps, ElementKind, IconProps, LayerProps,
    SliderProps, SpacerProps, TextProps, ToggleProps,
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
    Slider(SliderProps),
    Choice(ChoiceProps),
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
            Self::Slider(_) => ElementKind::Slider,
            Self::Choice(_) => ElementKind::Choice,
            Self::Bar(_) => ElementKind::Bar,
            Self::Icon(_) => ElementKind::Icon,
            Self::Spacer(_) => ElementKind::Spacer,
        }
    }

    /// Gives the reason why the values do not make an element of the kind.
    pub fn check(&self) -> Result<(), &'static str> {
        match self {
            Self::Slider(slider) => slider.check(),
            Self::Choice(choice) => choice.check(),
            _ => Ok(()),
        }
    }
}
