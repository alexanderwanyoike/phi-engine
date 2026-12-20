use phi_scene::{ImagePath, TextureFileLink, TextureLink};
use serde::{Deserialize, Serialize};

use crate::{
    BarProps, ButtonProps, ChoiceProps, ContainerProps, ElementKind, FontPath, IconProps,
    ImageProps, LayerProps, SliderProps, SpacerProps, TextProps, ToggleProps,
};

/// The properties of an element. The variant gives the kind, so a kind cannot have the properties of another kind.
/// Scripts give it as `{ "kind": "text", "props": { ... } }`, with all the properties of the kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "props", rename_all = "snake_case")]
pub enum ElementProps<L = TextureLink> {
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
    Image(ImageProps<L>),
    Spacer(SpacerProps),
}

pub type ElementFileProps = ElementProps<TextureFileLink<ImagePath>>;

impl<L> ElementProps<L> {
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
            Self::Image(_) => ElementKind::Image,
            Self::Spacer(_) => ElementKind::Spacer,
        }
    }

    /// The project font of a text or of the options of a choice. None is the engine font.
    pub fn font(&self) -> Option<&FontPath> {
        match self {
            Self::Text(text) => text.font.as_ref(),
            Self::Choice(choice) => choice.font.as_ref(),
            _ => None,
        }
    }

    /// Gives the reason why the values do not make an element of the kind.
    pub fn check(&self) -> Result<(), &'static str> {
        match self {
            Self::Text(text) => text.size.check(),
            Self::Slider(slider) => slider.check(),
            Self::Choice(choice) => choice.check(),
            Self::Image(image) => image.check(),
            _ => Ok(()),
        }
    }

    /// Converts the source of an image and keeps every other property.
    pub fn try_map_source<M, E>(
        self,
        map: impl FnOnce(L) -> Result<M, E>,
    ) -> Result<ElementProps<M>, E> {
        Ok(match self {
            Self::Layer(props) => ElementProps::Layer(props),
            Self::Row(props) => ElementProps::Row(props),
            Self::Column(props) => ElementProps::Column(props),
            Self::Text(props) => ElementProps::Text(props),
            Self::Button(props) => ElementProps::Button(props),
            Self::Toggle(props) => ElementProps::Toggle(props),
            Self::Slider(props) => ElementProps::Slider(props),
            Self::Choice(props) => ElementProps::Choice(props),
            Self::Bar(props) => ElementProps::Bar(props),
            Self::Icon(props) => ElementProps::Icon(props),
            Self::Image(props) => ElementProps::Image(props.try_map_source(map)?),
            Self::Spacer(props) => ElementProps::Spacer(props),
        })
    }
}
