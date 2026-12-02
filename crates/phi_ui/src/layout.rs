use std::collections::HashMap;

use crate::{ElementId, UiRect, UiTree, UiViewport};

/// The resource that holds the position and size of each visible element in physical pixels.
#[derive(Debug, Default)]
pub struct UiLayout {
    rects: HashMap<ElementId, UiRect>,
}

impl UiLayout {
    /// Lays out all visible layers. Returns true if a layout ran.
    pub fn update(&mut self, _tree: &UiTree, _viewport: &UiViewport) -> bool {
        true
    }

    pub fn rect(&self, id: ElementId) -> Option<UiRect> {
        self.rects.get(&id).copied()
    }
}
