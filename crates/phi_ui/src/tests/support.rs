use cosmic_text::skrifa::prelude::{FontRef, LocationRef, MetadataProvider, Size};

use crate::{
    Align, BarProps, ButtonProps, ChoiceProps, ContainerProps, Element, ElementId, ElementProps,
    IconProps, IconShape, LayerProps, OwnerId, SizeToken, SliderProps, TextProps, TextSize,
    ToggleProps, UiColor, UiFonts, UiLayout, UiRect, UiTree, UiViewport,
};

pub const OWNER: OwnerId = OwnerId(1);

pub fn layer(props: LayerProps) -> Element {
    Element {
        parent: None,
        owner: OWNER,
        props: ElementProps::Layer(props),
    }
}

pub fn child(parent: u32, props: ElementProps) -> Element {
    Element {
        parent: Some(ElementId(parent)),
        owner: OWNER,
        props,
    }
}

/// Inserts each element with the next ID, from 1.
pub fn tree_of(elements: Vec<Element>) -> UiTree {
    let mut tree = UiTree::new();
    for (index, element) in elements.into_iter().enumerate() {
        let id = ElementId(index as u32 + 1);
        tree.insert(id, element).expect("the test tree is valid");
    }
    tree
}

pub fn bar(width: f32, height: f32) -> ElementProps {
    ElementProps::Bar(BarProps {
        value: 0.5,
        width,
        height,
        fill: UiColor::hex(0xD98A4E),
        track: UiColor::hex(0x15191B),
    })
}

/// Lays out the tree once in a window of this size, with a display scale of 1.
pub fn layout_of(tree: &UiTree, width: u32, height: u32) -> UiLayout {
    let mut layout = UiLayout::default();
    layout.update(
        tree,
        &UiViewport::new(width, height, 1.0),
        &mut UiFonts::new(),
    );
    layout
}

pub fn rect_of(layout: &UiLayout, id: u32) -> UiRect {
    layout
        .rect(ElementId(id))
        .unwrap_or_else(|| panic!("element {id} has a layout"))
}

pub fn icon(size: f32) -> ElementProps {
    ElementProps::Icon(IconProps {
        shape: IconShape::Circle,
        size,
        color: UiColor::hex(0xF2EEE6),
    })
}

pub fn text(content: &str, size: SizeToken) -> ElementProps {
    ElementProps::Text(TextProps {
        font: None,
        content: content.to_owned(),
        size: TextSize::Token(size),
        color: UiColor::hex(0xF2EEE6),
        outline: None,
        emissive: 1.0,
    })
}

pub const BUTTON_BACKGROUND: UiColor = UiColor::hex(0x2B3134);

pub fn button(disabled: bool) -> ElementProps {
    ElementProps::Button(ButtonProps {
        disabled,
        background: BUTTON_BACKGROUND,
        corner_radius: 8.0,
        padding: 10.0,
    })
}

pub const MARK: UiColor = UiColor::hex(0xF2EEE6);

pub fn toggle_props(value: bool) -> ToggleProps {
    ToggleProps {
        value,
        background: BUTTON_BACKGROUND,
        color: MARK,
        corner_radius: 8.0,
        padding: 10.0,
    }
}

pub fn toggle(value: bool) -> ElementProps {
    ElementProps::Toggle(toggle_props(value))
}

/// A column that makes its children as wide as its widest child, as a settings menu does.
pub fn stretched_column() -> ElementProps {
    ElementProps::Column(ContainerProps {
        gap: 12.0,
        align: Align::Stretch,
        ..ContainerProps::default()
    })
}

pub const TRACK: UiColor = UiColor::hex(0x15191B);

pub fn slider_props(min: f32, max: f32, step: f32, value: f32) -> SliderProps {
    SliderProps {
        min,
        max,
        step,
        value,
        track_width: 240.0,
        background: BUTTON_BACKGROUND,
        color: MARK,
        track: TRACK,
        corner_radius: 8.0,
        padding: 10.0,
    }
}

pub fn slider(min: f32, max: f32, step: f32, value: f32) -> ElementProps {
    ElementProps::Slider(slider_props(min, max, step, value))
}

pub fn choice_props(options: &[&str], selected: usize) -> ChoiceProps {
    ChoiceProps {
        options: options.iter().map(|&option| option.to_owned()).collect(),
        selected,
        background: BUTTON_BACKGROUND,
        color: MARK,
        corner_radius: 8.0,
        padding: 10.0,
        font: None,
    }
}

pub fn choice(options: &[&str], selected: usize) -> ElementProps {
    ElementProps::Choice(choice_props(options, selected))
}

/// The height in pixels of the outline of the letter H of a font file at this font size.
pub fn h_height(font: &[u8], font_size: f32) -> f32 {
    let face = FontRef::new(font).expect("the font parses");
    let glyph = face.charmap().map('H').expect("the font has an H");
    let bounds = face
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .bounds(glyph)
        .expect("the H has an outline");
    let units_per_em = face
        .metrics(Size::unscaled(), LocationRef::default())
        .units_per_em;
    (bounds.y_max - bounds.y_min) * font_size / f32::from(units_per_em)
}
