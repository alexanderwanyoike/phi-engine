use std::collections::HashMap;
use std::sync::Arc;

use cosmic_text::Buffer;

use crate::layout_pass::lay_out;
use crate::{ElementId, Overflow, UiFonts, UiRect, UiTree, UiViewport};

/// The resource that holds the position and size of each visible element in physical pixels.
#[derive(Debug, Default)]
pub struct UiLayout {
    rects: HashMap<ElementId, UiRect>,
    parts: HashMap<ElementId, UiRect>,
    texts: HashMap<ElementId, Arc<Buffer>>,
    /// The layout revision of the tree and the viewport of the last layout.
    laid_out: Option<(u64, UiViewport)>,
}

impl UiLayout {
    /// Lays out all visible layers if the window, the text scale or the size or place of an
    /// element can have changed after the last layout. Returns true if a layout ran.
    pub fn update(&mut self, tree: &UiTree, viewport: &UiViewport, fonts: &mut UiFonts) -> bool {
        let inputs = Some((tree.layout_revision(), *viewport));
        if self.laid_out == inputs {
            return false;
        }
        let laid_out = lay_out(tree, viewport, fonts);
        self.rects = laid_out.rects;
        self.parts = laid_out.parts;
        self.texts = laid_out
            .texts
            .into_iter()
            .map(|(id, buffer)| (id, Arc::new(buffer)))
            .collect();
        self.laid_out = inputs;
        true
    }

    /// The elements of the last layout that are not fully on the screen, in ID order.
    pub fn overflow_report(&self) -> Vec<Overflow> {
        let Some((_, viewport)) = self.laid_out else {
            return Vec::new();
        };
        let screen = UiRect::new(0.0, 0.0, viewport.width as f32, viewport.height as f32);
        let mut report: Vec<Overflow> = self
            .rects
            .iter()
            .filter(|(_, rect)| !screen.contains(rect))
            .map(|(&element, &rect)| Overflow { element, rect })
            .collect();
        report.sort_by_key(|overflow| overflow.element);
        report
    }

    /// The scale of the last layout. Before the first layout there are no rectangles to scale.
    pub(crate) fn scale(&self) -> f32 {
        self.laid_out.map_or(1.0, |(_, viewport)| viewport.scale())
    }

    /// The text scale of the last layout.
    pub(crate) fn text_scale(&self) -> f32 {
        self.laid_out
            .map_or(1.0, |(_, viewport)| viewport.text_scale)
    }

    pub fn rect(&self, id: ElementId) -> Option<UiRect> {
        self.rects.get(&id).copied()
    }

    /// The value part of a control, such as the box of a toggle.
    pub fn part(&self, id: ElementId) -> Option<UiRect> {
        self.parts.get(&id).copied()
    }

    /// The shaped text of a visible text element, which the renderer draws in the rectangle of
    /// the element, or the shaped selected option of a visible choice.
    pub fn text(&self, id: ElementId) -> Option<&Arc<Buffer>> {
        self.texts.get(&id)
    }
}
