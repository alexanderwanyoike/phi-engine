use taffy::prelude::{length, FlexDirection, Size, Style};

use crate::ElementProps;

/// The taffy style of an element, with all lengths in physical pixels.
/// Bevy also gives taffy physical pixels, so that taffy rounds each edge to a whole pixel.
pub(crate) fn style_of(props: &ElementProps, scale: f32) -> Style {
    match props {
        ElementProps::Layer(_) => layer_style(),
        ElementProps::Bar(bar) => Style {
            size: Size {
                width: length(bar.width * scale),
                height: length(bar.height * scale),
            },
            flex_shrink: 0.0,
            ..Style::default()
        },
        _ => Style::default(),
    }
}

/// A layer puts its children in a column.
pub(crate) fn layer_style() -> Style {
    Style {
        flex_direction: FlexDirection::Column,
        ..Style::default()
    }
}
