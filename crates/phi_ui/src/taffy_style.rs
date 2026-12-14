use taffy::prelude::{length, AlignItems, FlexDirection, FlexWrap, JustifyContent, Size, Style};

use crate::control_parts::LABEL_GAP;
use crate::{Align, ButtonProps, ContainerProps, ElementProps};

/// The taffy style of an element, with all lengths in physical pixels.
/// Bevy also gives taffy physical pixels, so that taffy rounds each edge to a whole pixel.
pub(crate) fn style_of(props: &ElementProps, scale: f32) -> Style {
    match props {
        ElementProps::Layer(_) => layer_style(),
        ElementProps::Row(row) => container_style(row, FlexDirection::Row, scale),
        ElementProps::Column(column) => container_style(column, FlexDirection::Column, scale),
        ElementProps::Button(button) => button_style(button, scale),
        ElementProps::Toggle(toggle) => control_style(toggle.padding, scale),
        ElementProps::Slider(slider) => control_style(slider.padding, scale),
        ElementProps::Choice(choice) => control_style(choice.padding, scale),
        ElementProps::Bar(bar) => fixed_size(bar.width * scale, bar.height * scale),
        ElementProps::Icon(icon) => fixed_size(icon.size * scale, icon.size * scale),
        ElementProps::Image(image) => fixed_size(image.width * scale, image.height * scale),
        ElementProps::Spacer(spacer) => Style {
            flex_basis: length(spacer.size * scale),
            flex_grow: if spacer.grow { 1.0 } else { 0.0 },
            flex_shrink: 0.0,
            ..Style::default()
        },
        // The measure function of the layout gives a text element the size of its text.
        ElementProps::Text(_) => Style::default(),
    }
}

/// Bars, icons and the value parts of controls keep their size, so that a row that is too long
/// overflows and the overflow report finds it.
pub(crate) fn fixed_size(width: f32, height: f32) -> Style {
    Style {
        size: Size {
            width: length(width),
            height: length(height),
        },
        flex_shrink: 0.0,
        ..Style::default()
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
    Style {
        flex_direction: direction,
        gap: length(props.gap * scale),
        padding: length(props.padding * scale),
        align_items: align_items(props.align),
        flex_wrap: if props.wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        ..Style::default()
    }
}

/// A button puts its label in its centre, also when a column stretches it.
fn button_style(props: &ButtonProps, scale: f32) -> Style {
    Style {
        flex_direction: FlexDirection::Row,
        padding: length(props.padding * scale),
        align_items: AlignItems::CENTER,
        justify_content: JustifyContent::CENTER,
        ..Style::default()
    }
}

/// A control puts its label at the start and its value part at the end, also when a column
/// stretches it.
fn control_style(padding: f32, scale: f32) -> Style {
    Style {
        flex_direction: FlexDirection::Row,
        padding: length(padding * scale),
        gap: length(LABEL_GAP * scale),
        align_items: AlignItems::CENTER,
        justify_content: JustifyContent::SPACE_BETWEEN,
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
