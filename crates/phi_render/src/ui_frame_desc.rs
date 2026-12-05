use std::collections::HashMap;
use std::sync::Arc;

use cosmic_text::Buffer;
use phi_ui::{DrawLayer, ElementId, UiDrawList};

use crate::UiOverlayDesc;

/// The interface of a frame: the draw list and the shaped text of its text areas.
#[derive(Debug, Clone, Default)]
pub struct UiFrameDesc {
    pub draw_list: UiDrawList,
    /// The shaped text of each text area that has text in `UiLayout`. The buffers are the
    /// buffers of the layout, so the extract step copies no text.
    pub texts: HashMap<ElementId, Arc<Buffer>>,
    /// The engine's UI is separate from the game's elements and is always drawn last.
    pub overlay: Option<UiOverlayDesc>,
}

impl UiFrameDesc {
    /// Layers in draw order and the shaped text in each layer's namespace.
    pub fn layers(&self) -> impl Iterator<Item = (&DrawLayer, &HashMap<ElementId, Arc<Buffer>>)> {
        self.draw_list
            .layers
            .iter()
            .map(|layer| (layer, &self.texts))
            .chain(
                self.overlay
                    .iter()
                    .map(|overlay| (&overlay.layer, &overlay.texts)),
            )
    }
}
