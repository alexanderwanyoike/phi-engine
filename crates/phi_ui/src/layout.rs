use std::collections::HashMap;

use crate::layout_pass::lay_out;
use crate::{ElementId, Overflow, UiFonts, UiRect, UiTree, UiViewport};

/// The resource that holds the position and size of each visible element in physical pixels.
#[derive(Debug, Default)]
pub struct UiLayout {
    rects: HashMap<ElementId, UiRect>,
    /// The tree revision and the viewport of the last layout.
    laid_out: Option<(u64, UiViewport)>,
}

impl UiLayout {
    /// Lays out all visible layers if an element, the window or the text scale changed
    /// after the last layout. Returns true if a layout ran.
    pub fn update(&mut self, tree: &UiTree, viewport: &UiViewport, _fonts: &mut UiFonts) -> bool {
        let inputs = Some((tree.revision(), *viewport));
        if self.laid_out == inputs {
            return false;
        }
        self.rects = lay_out(tree, viewport);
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

    pub fn rect(&self, id: ElementId) -> Option<UiRect> {
        self.rects.get(&id).copied()
    }
}
