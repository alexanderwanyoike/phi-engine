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

    /// The nearest element in the direction from an element. An element straight in the
    /// direction is nearer than one at the side at the same distance.
    pub(crate) fn next(&self, from: ElementId, direction: NavDirection) -> Option<ElementId> {
        let start = centre(&self.target(from)?.rect);
        let along_direction = direction.vector();
        self.targets
            .iter()
            .filter_map(|target| {
                let offset = centre(&target.rect) - start;
                let along = offset.dot(along_direction);
                // Half a pixel, so that an element on the same line is not in the direction.
                (along > 0.5).then(|| {
                    let across = (offset - along_direction * along).length();
                    (along + 2.0 * across, target.id)
                })
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, id)| id)
    }
}

fn centre(rect: &UiRect) -> Vec2 {
    Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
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
