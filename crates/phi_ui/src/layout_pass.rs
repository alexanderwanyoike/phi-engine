use std::collections::HashMap;

use phi_core::Vec2;
use taffy::prelude::{AvailableSpace, NodeId, Size, Style, TaffyTree};

use crate::taffy_style::{layer_style, style_of};
use crate::{ElementId, LayerProps, UiRect, UiTree, UiViewport};

/// The space between the layers and the edges of the screen, in UI units.
const EDGE_MARGIN: f32 = 32.0;

// Taffy returns an error only for node IDs that it did not make. This file uses only the IDs that taffy gives.
const TAFFY_NODE: &str = "taffy knows each node that it made";

/// Lays out each visible layer and gives the rectangle of each of its elements in physical pixels.
pub(crate) fn lay_out(tree: &UiTree, viewport: &UiViewport) -> HashMap<ElementId, UiRect> {
    let scale = viewport.scale();
    let margin = Vec2::splat(EDGE_MARGIN * scale);
    let screen = Vec2::new(viewport.width as f32, viewport.height as f32);
    let area = (screen - 2.0 * margin).max(Vec2::ZERO);

    let mut rects = HashMap::new();
    for (id, props) in tree.layers().filter(|(_, props)| props.visible) {
        let mut pass = LayerPass {
            tree,
            scale,
            taffy: TaffyTree::new(),
            nodes: HashMap::new(),
        };
        let root = pass.add(id, layer_style());
        pass.taffy
            .compute_layout(
                root,
                Size {
                    width: AvailableSpace::Definite(area.x),
                    height: AvailableSpace::Definite(area.y),
                },
            )
            .expect(TAFFY_NODE);
        let origin = pass.layer_origin(root, props, margin, area);
        pass.place(id, origin, &mut rects);
    }
    rects
}

struct LayerPass<'a> {
    tree: &'a UiTree,
    scale: f32,
    taffy: TaffyTree,
    nodes: HashMap<ElementId, NodeId>,
}

impl LayerPass<'_> {
    fn add(&mut self, id: ElementId, style: Style) -> NodeId {
        let tree = self.tree;
        let children: Vec<NodeId> = tree
            .children(id)
            .iter()
            .filter_map(|&child| {
                let style = style_of(&tree.get(child)?.props, self.scale);
                Some(self.add(child, style))
            })
            .collect();
        let node = self
            .taffy
            .new_with_children(style, &children)
            .expect(TAFFY_NODE);
        self.nodes.insert(id, node);
        node
    }

    fn layer_origin(&self, root: NodeId, props: &LayerProps, margin: Vec2, area: Vec2) -> Vec2 {
        let size = self.taffy.layout(root).expect(TAFFY_NODE).size;
        let at_anchor = props.anchor.place(Vec2::new(size.width, size.height), area);
        (margin + at_anchor + props.offset * self.scale).round()
    }

    fn place(&self, id: ElementId, origin: Vec2, rects: &mut HashMap<ElementId, UiRect>) {
        let Some(&node) = self.nodes.get(&id) else {
            return;
        };
        let layout = self.taffy.layout(node).expect(TAFFY_NODE);
        let position = origin + Vec2::new(layout.location.x, layout.location.y);
        rects.insert(
            id,
            UiRect::new(
                position.x,
                position.y,
                layout.size.width,
                layout.size.height,
            ),
        );
        for &child in self.tree.children(id) {
            self.place(child, position, rects);
        }
    }
}
