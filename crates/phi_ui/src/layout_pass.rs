use std::collections::HashMap;

use cosmic_text::Buffer;
use phi_core::Vec2;
use taffy::prelude::{AvailableSpace, NodeId, Size, Style, TaffyTree};

use crate::control_parts::{choice_part_size, part_size};
use crate::laid_out::LaidOut;
use crate::taffy_style::{fixed_size, layer_style, style_of};
use crate::text_measure::{measure_text, shape};
use crate::{
    ChoiceProps, ElementId, ElementProps, LayerProps, SizeToken, TextProps, TextSize, UiFonts,
    UiRect, UiTree, UiViewport,
};

/// The space between the layers and the edges of the screen, in UI units.
const EDGE_MARGIN: f32 = 32.0;

// Taffy returns an error only for node IDs that it did not make. This file uses only the IDs that taffy gives.
const TAFFY_NODE: &str = "taffy knows each node that it made";

/// Lays out each visible layer and gives the rectangle of each of its elements in physical pixels.
/// `same_layout` must compare each element property that this pass reads.
pub(crate) fn lay_out(tree: &UiTree, viewport: &UiViewport, fonts: &mut UiFonts) -> LaidOut {
    let scale = viewport.scale();
    let margin = Vec2::splat(EDGE_MARGIN * scale);
    let screen = Vec2::new(viewport.width as f32, viewport.height as f32);
    let area = (screen - 2.0 * margin).max(Vec2::ZERO);

    let mut laid_out = LaidOut::default();
    for (id, props) in tree.layers().filter(|(_, props)| props.visible) {
        let mut pass = LayerPass {
            tree,
            viewport,
            fonts: &mut *fonts,
            taffy: TaffyTree::new(),
            nodes: HashMap::new(),
            parts: HashMap::new(),
            texts: HashMap::new(),
            options: HashMap::new(),
        };
        let root = pass.add(id, layer_style());
        pass.compute(root, area);
        let origin = pass.layer_origin(root, props, margin, area);
        pass.place(id, origin, &mut laid_out);
        laid_out.texts.extend(pass.finish_texts());
    }
    laid_out
}

struct LayerPass<'a> {
    tree: &'a UiTree,
    viewport: &'a UiViewport,
    fonts: &'a mut UiFonts,
    /// The context of a text node is its element, so that the measure function finds its text.
    taffy: TaffyTree<ElementId>,
    nodes: HashMap<ElementId, NodeId>,
    /// The value part of each control, after the children of the control.
    parts: HashMap<ElementId, NodeId>,
    texts: HashMap<ElementId, Buffer>,
    /// The selected option of each choice, which keeps the shape that it has on one line.
    options: HashMap<ElementId, Buffer>,
}

impl LayerPass<'_> {
    fn add(&mut self, id: ElementId, style: Style) -> NodeId {
        let tree = self.tree;
        if let Some(ElementProps::Text(text)) = tree.get(id).map(|element| &element.props) {
            let buffer = self.fonts.text_buffer(text, self.viewport);
            self.texts.insert(id, buffer);
            let node = self
                .taffy
                .new_leaf_with_context(style, id)
                .expect(TAFFY_NODE);
            self.nodes.insert(id, node);
            return node;
        }
        let scale = self.viewport.scale();
        let mut children: Vec<NodeId> = tree
            .children(id)
            .iter()
            .filter_map(|&child| {
                let style = style_of(&tree.get(child)?.props, scale);
                Some(self.add(child, style))
            })
            .collect();
        let part_size = tree.get(id).and_then(|element| match &element.props {
            ElementProps::Choice(choice) => Some(self.add_options(id, choice)),
            props => part_size(props, scale),
        });
        if let Some(size) = part_size {
            let part = self
                .taffy
                .new_leaf(fixed_size(size.x, size.y))
                .expect(TAFFY_NODE);
            self.parts.insert(id, part);
            children.push(part);
        }
        let node = self
            .taffy
            .new_with_children(style, &children)
            .expect(TAFFY_NODE);
        self.nodes.insert(id, node);
        node
    }

    /// Shapes the options of a choice, keeps the selected option, and gives the size of the
    /// value part, which holds the widest option. Thus the choice does not change its size
    /// when the player selects another option.
    fn add_options(&mut self, id: ElementId, choice: &ChoiceProps) -> Vec2 {
        let mut widest: f32 = 0.0;
        let mut line_height: f32 = 0.0;
        for (index, option) in choice.options.iter().enumerate() {
            let text = TextProps {
                content: option.clone(),
                font: choice.font.clone(),
                size: TextSize::Token(SizeToken::Body),
                color: choice.color,
                emissive: TextProps::DEFAULT_EMISSIVE,
                outline: None,
            };
            let mut buffer = self.fonts.text_buffer(&text, self.viewport);
            let (width, height) = shape(&mut buffer, self.fonts.system_mut(), None);
            widest = widest.max(width);
            line_height = line_height.max(height);
            if index == choice.selected {
                self.options.insert(id, buffer);
            }
        }
        choice_part_size(widest, line_height, self.viewport.scale())
    }

    fn compute(&mut self, root: NodeId, area: Vec2) {
        let available = Size {
            width: AvailableSpace::Definite(area.x),
            height: AvailableSpace::Definite(area.y),
        };
        let (texts, system) = (&mut self.texts, self.fonts.system_mut());
        self.taffy
            .compute_layout_with_measure(root, available, |inputs, _, context, style| {
                taffy::compute_leaf_layout(
                    inputs,
                    style,
                    |_, _| 0.0,
                    |known, space| match context.and_then(|id| texts.get_mut(id)) {
                        Some(buffer) => measure_text(buffer, system, known, space),
                        None => Size::ZERO,
                    },
                )
            })
            .expect(TAFFY_NODE);
    }

    /// Shapes each text again in the width that the layout gave it. The width before rounding
    /// is the width that the measure function gave, so the lines break at the same words.
    fn finish_texts(self) -> HashMap<ElementId, Buffer> {
        let mut texts = self.texts;
        let system = self.fonts.system_mut();
        for (id, buffer) in &mut texts {
            let width = self
                .nodes
                .get(id)
                .map(|&node| self.taffy.unrounded_layout(node).size.width);
            shape(buffer, system, width);
        }
        texts.extend(self.options);
        texts
    }

    fn layer_origin(&self, root: NodeId, props: &LayerProps, margin: Vec2, area: Vec2) -> Vec2 {
        let size = self.taffy.layout(root).expect(TAFFY_NODE).size;
        let at_anchor = props.anchor.place(Vec2::new(size.width, size.height), area);
        (margin + at_anchor + props.offset * self.viewport.scale()).round()
    }

    fn place(&self, id: ElementId, origin: Vec2, laid_out: &mut LaidOut) {
        let Some(&node) = self.nodes.get(&id) else {
            return;
        };
        let rect = self.rect_of(node, origin);
        laid_out.rects.insert(id, rect);
        let position = Vec2::new(rect.x, rect.y);
        if let Some(&part) = self.parts.get(&id) {
            laid_out.parts.insert(id, self.rect_of(part, position));
        }
        for &child in self.tree.children(id) {
            self.place(child, position, laid_out);
        }
    }

    /// The rectangle of a node in the node that starts at `origin`.
    fn rect_of(&self, node: NodeId, origin: Vec2) -> UiRect {
        let layout = self.taffy.layout(node).expect(TAFFY_NODE);
        UiRect::new(
            origin.x + layout.location.x,
            origin.y + layout.location.y,
            layout.size.width,
            layout.size.height,
        )
    }
}
