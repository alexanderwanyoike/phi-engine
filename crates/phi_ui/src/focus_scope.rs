use phi_core::Vec2;

use crate::{ElementId, ElementProps, NavDirection, UiLayout, UiRect, UiTree};

/// The elements that can take the focus in this frame, with their rectangles: each enabled
/// button of the visible layers, in draw order and then in tree order.
pub(crate) struct FocusScope {
    targets: Vec<(ElementId, UiRect)>,
}

impl FocusScope {
    pub(crate) fn new(tree: &UiTree, layout: &UiLayout) -> Self {
        let mut layers: Vec<_> = tree.layers().filter(|(_, props)| props.visible).collect();
        // A stable sort keeps the order in which layers were added when their orders are equal.
        layers.sort_by_key(|(_, props)| props.order);
        let mut targets = Vec::new();
        for (layer, _) in layers {
            add_targets(tree, layout, layer, &mut targets);
        }
        Self { targets }
    }

    pub(crate) fn contains(&self, id: ElementId) -> bool {
        self.targets.iter().any(|&(target, _)| target == id)
    }

    pub(crate) fn first(&self) -> Option<ElementId> {
        self.targets.first().map(|&(id, _)| id)
    }

    /// The element at a point in physical pixels. A layer that draws later is on top.
    pub(crate) fn at(&self, point: Vec2) -> Option<ElementId> {
        self.targets
            .iter()
            .rev()
            .find(|(_, rect)| rect.contains_point(point))
            .map(|&(id, _)| id)
    }

    /// The nearest element in the direction from an element. An element straight in the
    /// direction is nearer than one at the side at the same distance.
    pub(crate) fn next(&self, from: ElementId, direction: NavDirection) -> Option<ElementId> {
        let (_, from_rect) = self.targets.iter().find(|&&(id, _)| id == from)?;
        let start = centre(from_rect);
        let along_direction = direction.vector();
        self.targets
            .iter()
            .filter_map(|(id, rect)| {
                let offset = centre(rect) - start;
                let along = offset.dot(along_direction);
                // Half a pixel, so that an element on the same line is not in the direction.
                (along > 0.5).then(|| {
                    let across = (offset - along_direction * along).length();
                    (along + 2.0 * across, *id)
                })
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, id)| id)
    }
}

fn centre(rect: &UiRect) -> Vec2 {
    Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

fn add_targets(
    tree: &UiTree,
    layout: &UiLayout,
    id: ElementId,
    targets: &mut Vec<(ElementId, UiRect)>,
) {
    let Some(element) = tree.get(id) else {
        return;
    };
    if let ElementProps::Button(button) = &element.props {
        if let (false, Some(rect)) = (button.disabled, layout.rect(id)) {
            targets.push((id, rect));
        }
    }
    for &child in tree.children(id) {
        add_targets(tree, layout, child, targets);
    }
}
