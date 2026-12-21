use crate::control_parts::{check_mark, choice_arrows, choice_option, slider_shapes, BOX_EDGE};
use crate::text_measure::shaped_size;
use crate::{
    AreaOutline, DrawLayer, ElementId, ElementProps, IconShape, ShapeKind, TextProps, UiColor,
    UiLayout, UiRect, UiShape, UiTextArea, UiTree,
};

/// The colour of the focus ring. It has a contrast of 10.9:1 on the default panel.
const FOCUS_RING: UiColor = UiColor::hex(0xF2C46B);
/// The width of the focus ring and the gap between it and the element, in UI units. The ring
/// shows the focus by its shape, so a player who cannot see its colour still sees it.
const RING_WIDTH: f32 = 3.0;
const RING_GAP: f32 = 3.0;

/// The resource that tells the renderer what to draw: the visible layers, from the bottom of the
/// picture to the top (see `LayerProps::draw_key`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDrawList {
    pub layers: Vec<DrawLayer>,
}

impl UiDrawList {
    /// Makes the draw list from a tree and its layout, with a ring around the focused element
    /// over the other shapes of its layer.
    pub fn build(tree: &UiTree, layout: &UiLayout, focus: Option<ElementId>) -> Self {
        let scale = layout.scale();
        let mut visible: Vec<_> = tree.layers().filter(|(_, props)| props.visible).collect();
        // A stable sort keeps the order in which layers were added when their keys are equal.
        visible.sort_by_key(|(_, props)| props.draw_key());
        let layers = visible
            .into_iter()
            .map(|(id, props)| {
                let mut layer = DrawLayer {
                    layer: id,
                    order: props.order,
                    bloom: props.bloom,
                    graphics: Vec::new(),
                    texts: Vec::new(),
                };
                add_element(tree, layout, id, scale, &mut layer);
                let ring = focus
                    .filter(|&focused| tree.layer_of(focused) == Some(id))
                    .and_then(|focused| focus_ring(tree, layout, focused, scale));
                layer.graphics.extend(ring.map(crate::UiGraphic::Shape));
                layer
            })
            .collect();
        Self { layers }
    }
}

/// Adds the shapes and the text of an element and then of its children, so that children draw over their parent.
fn add_element(tree: &UiTree, layout: &UiLayout, id: ElementId, scale: f32, layer: &mut DrawLayer) {
    let (Some(element), Some(rect)) = (tree.get(id), layout.rect(id)) else {
        return;
    };
    match &element.props {
        ElementProps::Row(container) | ElementProps::Column(container) => {
            if let Some(color) = container.background {
                layer.push_shape(rounded(rect, color, container.corner_radius * scale));
            }
        }
        ElementProps::Button(button) => layer.push_shape(rounded(
            rect,
            button.background,
            button.corner_radius * scale,
        )),
        ElementProps::Toggle(toggle) => {
            layer.push_shape(rounded(
                rect,
                toggle.background,
                toggle.corner_radius * scale,
            ));
            if let Some(part) = layout.part(id) {
                layer.push_shape(UiShape {
                    kind: ShapeKind::Outline {
                        width: BOX_EDGE * scale,
                    },
                    rect: part,
                    color: toggle.color,
                    corner_radius: BOX_EDGE * scale,
                });
                if toggle.value {
                    layer.push_shape(flat(
                        ShapeKind::Check,
                        check_mark(part, scale),
                        toggle.color,
                    ));
                }
            }
        }
        ElementProps::Slider(slider) => {
            layer.push_shape(rounded(
                rect,
                slider.background,
                slider.corner_radius * scale,
            ));
            if let Some(part) = layout.part(id) {
                let [track, fill, thumb] = slider_shapes(part, slider.fraction(), scale);
                layer.push_shape(rounded(track, slider.track, track.height / 2.0));
                layer.push_shape(rounded(fill, slider.color, fill.height / 2.0));
                layer.push_shape(flat(ShapeKind::Circle, thumb, slider.color));
            }
        }
        ElementProps::Choice(choice) => {
            layer.push_shape(rounded(
                rect,
                choice.background,
                choice.corner_radius * scale,
            ));
            if let (Some(part), Some(option)) = (layout.part(id), layout.text(id)) {
                let [left, right] = choice_arrows(part, scale);
                if choice.has_previous() {
                    layer.push_shape(flat(ShapeKind::ArrowLeft, left, choice.color));
                }
                if choice.has_next() {
                    layer.push_shape(flat(ShapeKind::ArrowRight, right, choice.color));
                }
                let (width, height) = shaped_size(option);
                layer.texts.push(UiTextArea {
                    element: id,
                    rect: choice_option(part, width, height),
                    color: choice.color,
                    emissive: TextProps::DEFAULT_EMISSIVE,
                    outline: None,
                });
            }
        }
        ElementProps::Bar(bar) => {
            let value = if bar.value.is_nan() {
                0.0
            } else {
                bar.value.clamp(0.0, 1.0)
            };
            // Taffy puts all other edges on whole pixels, so the fill edge is also on one.
            let filled = UiRect {
                width: (rect.width * value).round(),
                ..rect
            };
            layer.push_shape(flat(ShapeKind::Rect, rect, bar.track));
            layer.push_shape(flat(ShapeKind::Rect, filled, bar.fill));
        }
        ElementProps::Icon(icon) => {
            layer.push_shape(flat(shape_kind(icon.shape), rect, icon.color))
        }
        ElementProps::Image(image) => {
            layer.graphics.push(crate::UiGraphic::Image(crate::UiImage {
                source: image.source,
                rect,
                tint: image.tint,
            }))
        }
        ElementProps::Text(text) => layer.texts.push(UiTextArea {
            element: id,
            rect,
            color: text.color,
            emissive: text.emissive,
            // The outline grows with the letters, which the text scale also grows.
            outline: text.outline.map(|outline| AreaOutline {
                width: outline.width * scale * layout.text_scale(),
                color: outline.color,
            }),
        }),
        ElementProps::Layer(_) | ElementProps::Spacer(_) => {}
    }
    for &child in tree.children(id) {
        add_element(tree, layout, child, scale, layer);
    }
}

fn focus_ring(tree: &UiTree, layout: &UiLayout, id: ElementId, scale: f32) -> Option<UiShape> {
    let rect = layout.rect(id)?;
    let corner_radius = match &tree.get(id)?.props {
        // A script can disable the focused button after the focus moved in this frame.
        ElementProps::Button(button) if button.disabled => return None,
        ElementProps::Button(button) => button.corner_radius,
        ElementProps::Toggle(toggle) => toggle.corner_radius,
        ElementProps::Slider(slider) => slider.corner_radius,
        ElementProps::Choice(choice) => choice.corner_radius,
        _ => 0.0,
    };
    let grow = (RING_GAP + RING_WIDTH) * scale;
    Some(UiShape {
        kind: ShapeKind::Outline {
            width: RING_WIDTH * scale,
        },
        rect: UiRect {
            x: rect.x - grow,
            y: rect.y - grow,
            width: rect.width + 2.0 * grow,
            height: rect.height + 2.0 * grow,
        },
        color: FOCUS_RING,
        corner_radius: corner_radius * scale + grow,
    })
}

fn rounded(rect: UiRect, color: UiColor, corner_radius: f32) -> UiShape {
    UiShape {
        kind: ShapeKind::Rect,
        rect,
        color,
        corner_radius,
    }
}

fn flat(kind: ShapeKind, rect: UiRect, color: UiColor) -> UiShape {
    UiShape {
        kind,
        rect,
        color,
        corner_radius: 0.0,
    }
}

fn shape_kind(icon: IconShape) -> ShapeKind {
    match icon {
        IconShape::Circle => ShapeKind::Circle,
        IconShape::Square => ShapeKind::Rect,
        IconShape::Diamond => ShapeKind::Diamond,
        IconShape::Triangle => ShapeKind::Triangle,
        IconShape::Check => ShapeKind::Check,
    }
}
