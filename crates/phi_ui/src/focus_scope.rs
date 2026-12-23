use phi_core::Vec2;

use crate::{Control, ControlPart, ElementId, NavDirection, UiLayout, UiRect, UiTree};

/// One element that can take the focus in this frame.
struct Target {
    id: ElementId,
    rect: UiRect,
    /// The value part of a control, such as the track of a slider.
    part: Option<UiRect>,
    control: Control,
}

/// The elements that can take the focus in this frame, with their rectangles and controls:
/// each enabled button and each other control of the visible layers, in draw order and then
/// in tree order. While a modal layer is visible, only the controls of the top modal layer.
pub(crate) struct FocusScope {
    targets: Vec<Target>,
    modal: bool,
    /// Physical pixels for each UI unit in the layout of the targets.
    scale: f32,
}

impl FocusScope {
    pub(crate) fn new(tree: &UiTree, layout: &UiLayout) -> Self {
        let mut layers: Vec<_> = tree.layers().filter(|(_, props)| props.visible).collect();
        // A stable sort keeps the order in which layers were added when their keys are equal.
        layers.sort_by_key(|(_, props)| props.draw_key());
        let top_modal = layers.iter().rev().find(|(_, props)| props.modal);
        let roots: Vec<ElementId> = match top_modal {
            Some(&(modal, _)) => vec![modal],
            None => layers.iter().map(|&(id, _)| id).collect(),
        };
        let mut targets = Vec::new();
        for root in roots {
            add_targets(tree, layout, root, &mut targets);
        }
        Self {
            targets,
            modal: top_modal.is_some(),
            scale: layout.scale(),
        }
    }

    /// A visible modal layer keeps the focus and holds back the game actions.
    pub(crate) fn is_modal(&self) -> bool {
        self.modal
    }

    pub(crate) fn contains(&self, id: ElementId) -> bool {
        self.target(id).is_some()
    }

    pub(crate) fn first(&self) -> Option<ElementId> {
        self.targets.first().map(|target| target.id)
    }

    /// The control of an element that can take the focus.
    pub(crate) fn control(&self, id: ElementId) -> Option<Control> {
        self.target(id).map(|target| target.control)
    }

    /// The value part of an element that can take the focus.
    pub(crate) fn part(&self, id: ElementId) -> Option<UiRect> {
        self.target(id).and_then(|target| target.part)
    }

    fn target(&self, id: ElementId) -> Option<&Target> {
        self.targets.iter().find(|target| target.id == id)
    }

    /// The element and its part at a point in physical pixels. A layer that draws later is on top.
    pub(crate) fn at(&self, point: Vec2) -> Option<(ElementId, ControlPart)> {
        self.targets
            .iter()
            .rev()
            .find(|target| target.rect.contains_point(point))
            .map(|target| {
                let part = target.control.part_at(target.part, point.x, self.scale);
                (target.id, part)
            })
    }

    /// The nearest element in the direction from an element, with the candidate test of
    /// [CSS spatial navigation](https://www.w3.org/TR/css-nav-1/) and the rectangle gap and the
    /// tie-break of [Godot 4.4](https://github.com/godotengine/godot/blob/4.4-stable/scene/gui/control.cpp).
    /// An element counts only when its near edge is past the far edge of the start. The
    /// distance is the gap between the two rectangles along the direction plus twice the gap
    /// across it, so elements that overlap across the direction have no sideways distance. Of
    /// two elements at the same distance, the one whose centre is nearer the line of the start
    /// wins.
    pub(crate) fn next(&self, from: ElementId, direction: NavDirection) -> Option<ElementId> {
        let start = self.target(from)?.rect;
        let along_direction = direction.vector();
        let across_direction = along_direction.perp();
        let (_, far) = span(&start, along_direction);
        let start_across = span(&start, across_direction);
        self.targets
            .iter()
            .filter(|target| target.id != from)
            .filter_map(|target| {
                let (near, _) = span(&target.rect, along_direction);
                // Half a pixel, so that rounding does not drop an element that touches the start.
                (near > far - 0.5).then(|| {
                    let along = (near - far).max(0.0);
                    let across = gap(start_across, span(&target.rect, across_direction));
                    let distance = along + 2.0 * across;
                    let off_line = (centre(&target.rect) - centre(&start))
                        .dot(across_direction)
                        .abs();
                    (distance, off_line, target.id)
                })
            })
            .min_by(|(distance_a, off_line_a, _), (distance_b, off_line_b, _)| {
                distance_a
                    .total_cmp(distance_b)
                    .then(off_line_a.total_cmp(off_line_b))
            })
            .map(|(_, _, id)| id)
    }
}

fn centre(rect: &UiRect) -> Vec2 {
    Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

/// The first and the last point of the rectangle along an axis of the screen.
fn span(rect: &UiRect, axis: Vec2) -> (f32, f32) {
    let first = Vec2::new(rect.x, rect.y).dot(axis);
    let last = first + Vec2::new(rect.width, rect.height).dot(axis);
    (first.min(last), first.max(last))
}

/// The empty space between two spans, or zero when they overlap.
fn gap(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0.max(b.0) - a.1.min(b.1)).max(0.0)
}

fn add_targets(tree: &UiTree, layout: &UiLayout, id: ElementId, targets: &mut Vec<Target>) {
    let Some(element) = tree.get(id) else {
        return;
    };
    if let (Some(control), Some(rect)) = (Control::of(&element.props), layout.rect(id)) {
        targets.push(Target {
            id,
            rect,
            part: layout.part(id),
            control,
        });
    }
    for &child in tree.children(id) {
        add_targets(tree, layout, child, targets);
    }
}
