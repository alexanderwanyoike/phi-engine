use crate::control_parts::{check_mark, choice_arrows, choice_option, slider_shapes, BOX_EDGE};
use crate::text_measure::shaped_size;
use crate::{
    DrawLayer, ElementId, ElementProps, IconShape, ShapeKind, UiColor, UiLayout, UiRect, UiShape,
    UiTextArea, UiTree,
};

/// The colour of the focus ring. It has a contrast of 10.9:1 on the default panel.
const FOCUS_RING: UiColor = UiColor::hex(0xF2C46B);
/// The width of the focus ring and the gap between it and the element, in UI units. The ring
/// shows the focus by its shape, so a player who cannot see its colour still sees it.
const RING_WIDTH: f32 = 3.0;
const RING_GAP: f32 = 3.0;

/// The resource that tells the renderer what to draw: the visible layers, from the lowest draw order to the highest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDrawList {
    pub layers: Vec<DrawLayer>,
}

impl UiDrawList {
    /// Makes the draw list from a tree and its layout, with a ring around the focused element
    /// over the other shapes of its layer.
    pub fn build(tree: &UiTree, layout: &UiLayout, focus: Option<ElementId>) -> Self {
        let scale = layout.scale();
        let mut layers: Vec<DrawLayer> = tree
            .layers()
            .filter(|(_, props)| props.visible)
            .map(|(id, props)| {
                let mut layer = DrawLayer {
                    layer: id,
                    order: props.order,
                    shapes: Vec::new(),
                    texts: Vec::new(),
                };
                add_element(tree, layout, id, scale, &mut layer);
                let ring = focus
                    .filter(|&focused| tree.layer_of(focused) == Some(id))
                    .and_then(|focused| focus_ring(tree, layout, focused, scale));
                layer.shapes.extend(ring);
                layer
            })
            .collect();
        // A stable sort keeps the order in which layers were added when their draw orders are equal.
        layers.sort_by_key(|layer| layer.order);
        Self { layers }
    }
}

/// Adds the shapes and the text of an element and then of its children, so that children draw over their parent.
fn add_element(tree: &UiTree, layout: &UiLayout, id: ElementId, scale: f32, layer: &mut DrawLayer) {
    let shapes = &mut layer.shapes;
    let (Some(element), Some(rect)) = (tree.get(id), layout.rect(id)) else {
        return;
    };
    match &element.props {
        ElementProps::Row(container) | ElementProps::Column(container) => {
            if let Some(color) = container.background {
                shapes.push(UiShape {
                    kind: ShapeKind::Rect,
                    rect,
                    color,
                    corner_radius: container.corner_radius * scale,
                });
            }
        }
        ElementProps::Button(button) => shapes.push(UiShape {
            kind: ShapeKind::Rect,
            rect,
            color: button.background,
            corner_radius: button.corner_radius * scale,
        }),
        ElementProps::Toggle(toggle) => {
            shapes.push(UiShape {
                kind: ShapeKind::Rect,
                rect,
                color: toggle.background,
                corner_radius: toggle.corner_radius * scale,
            });
            if let Some(part) = layout.part(id) {
                shapes.push(UiShape {
                    kind: ShapeKind::Outline {
                        width: BOX_EDGE * scale,
                    },
                    rect: part,
                    color: toggle.color,
                    corner_radius: BOX_EDGE * scale,
                });
                if toggle.value {
                    shapes.push(flat(
                        ShapeKind::Check,
                        check_mark(part, scale),
                        toggle.color,
                    ));
                }
            }
        }
        ElementProps::Slider(slider) => {
            shapes.push(UiShape {
                kind: ShapeKind::Rect,
                rect,
                color: slider.background,
                corner_radius: slider.corner_radius * scale,
            });
            if let Some(part) = layout.part(id) {
                let [track, fill, thumb] = slider_shapes(part, slider.fraction(), scale);
                let round = |rect: UiRect, color| UiShape {
                    kind: ShapeKind::Rect,
                    rect,
                    color,
                    corner_radius: rect.height / 2.0,
                };
                shapes.push(round(track, slider.track));
                shapes.push(round(fill, slider.color));
                shapes.push(flat(ShapeKind::Circle, thumb, slider.color));
            }
        }
        ElementProps::Choice(choice) => {
            shapes.push(UiShape {
                kind: ShapeKind::Rect,
                rect,
                color: choice.background,
                corner_radius: choice.corner_radius * scale,
            });
            if let (Some(part), Some(option)) = (layout.part(id), layout.text(id)) {
                let [left, right] = choice_arrows(part, scale);
                if choice.has_previous() {
                    shapes.push(flat(ShapeKind::ArrowLeft, left, choice.color));
                }
                if choice.has_next() {
                    shapes.push(flat(ShapeKind::ArrowRight, right, choice.color));
                }
                let (width, height) = shaped_size(option);
                layer.texts.push(UiTextArea {
                    element: id,
                    rect: choice_option(part, width, height),
                    color: choice.color,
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
            shapes.push(flat(ShapeKind::Rect, rect, bar.track));
            shapes.push(flat(ShapeKind::Rect, filled, bar.fill));
        }
        ElementProps::Icon(icon) => shapes.push(flat(shape_kind(icon.shape), rect, icon.color)),
        ElementProps::Text(text) => layer.texts.push(UiTextArea {
            element: id,
            rect,
            color: text.color,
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
