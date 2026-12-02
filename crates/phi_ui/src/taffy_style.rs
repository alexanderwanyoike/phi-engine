use taffy::prelude::{length, AlignItems, FlexDirection, FlexWrap, Rect, Size, Style};

use crate::{Align, ContainerProps, ElementProps, Spacer};

/// The taffy style of an element, with all lengths in physical pixels.
/// Bevy also gives taffy physical pixels, so that taffy rounds each edge to a whole pixel.
pub(crate) fn style_of(props: &ElementProps, scale: f32) -> Style {
    match props {
        ElementProps::Layer(_) => layer_style(),
        ElementProps::Row(row) => container_style(row, FlexDirection::Row, scale),
        ElementProps::Column(column) => container_style(column, FlexDirection::Column, scale),
        ElementProps::Bar(bar) => Style {
            size: Size {
                width: length(bar.width * scale),
                height: length(bar.height * scale),
            },
            flex_shrink: 0.0,
            ..Style::default()
        },
        ElementProps::Icon(icon) => Style {
            size: Size {
                width: length(icon.size * scale),
                height: length(icon.size * scale),
            },
            flex_shrink: 0.0,
            ..Style::default()
        },
        ElementProps::Spacer(Spacer::Fixed(size)) => Style {
            flex_basis: length(size * scale),
            flex_shrink: 0.0,
            ..Style::default()
        },
        ElementProps::Spacer(Spacer::Grow) => Style {
            flex_grow: 1.0,
            ..Style::default()
        },
        // A text element has no size until a taffy measure function measures its text.
        ElementProps::Text(_) => Style::default(),
    }
}

/// A layer puts its children in a column.
pub(crate) fn layer_style() -> Style {
    Style {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::START,
        ..Style::default()
    }
}

fn container_style(props: &ContainerProps, direction: FlexDirection, scale: f32) -> Style {
    let gap = length(props.gap * scale);
    let padding = length(props.padding * scale);
    Style {
        flex_direction: direction,
        gap: Size {
            width: gap,
            height: gap,
        },
        padding: Rect {
            left: padding,
            right: padding,
            top: padding,
            bottom: padding,
        },
        align_items: align_items(props.align),
        flex_wrap: if props.wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        ..Style::default()
    }
}

fn align_items(align: Align) -> AlignItems {
    match align {
        Align::Start => AlignItems::START,
        Align::Center => AlignItems::CENTER,
        Align::End => AlignItems::END,
        Align::Stretch => AlignItems::STRETCH,
    }
}
