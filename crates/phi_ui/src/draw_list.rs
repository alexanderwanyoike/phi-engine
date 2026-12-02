use crate::{
    DrawLayer, ElementId, ElementProps, IconShape, ShapeKind, UiColor, UiLayout, UiRect, UiShape,
    UiTree,
};

/// The resource that tells the renderer what to draw: the visible layers, from the lowest draw order to the highest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDrawList {
    pub layers: Vec<DrawLayer>,
}

impl UiDrawList {
    /// Makes the draw list from a tree and its layout. `scale` is the scale of that layout.
    pub fn build(tree: &UiTree, layout: &UiLayout, scale: f32) -> Self {
        let mut layers: Vec<DrawLayer> = tree
            .layers()
            .filter(|(_, props)| props.visible)
            .map(|(id, props)| {
                let mut shapes = Vec::new();
                add_shapes(tree, layout, id, scale, &mut shapes);
                DrawLayer {
                    layer: id,
                    order: props.order,
                    shapes,
                }
            })
            .collect();
        // A stable sort keeps the order in which layers were added when their draw orders are equal.
        layers.sort_by_key(|layer| layer.order);
        Self { layers }
    }
}

/// Adds the shapes of an element and then of its children, so that children draw over their parent.
fn add_shapes(
    tree: &UiTree,
    layout: &UiLayout,
    id: ElementId,
    scale: f32,
    shapes: &mut Vec<UiShape>,
) {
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
        ElementProps::Layer(_) | ElementProps::Text(_) | ElementProps::Spacer(_) => {}
    }
    for &child in tree.children(id) {
        add_shapes(tree, layout, child, scale, shapes);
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
