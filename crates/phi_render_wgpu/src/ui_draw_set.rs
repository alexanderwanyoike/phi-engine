use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use phi_render::UiFrameDesc;
use phi_ui::{ElementId, UiGraphic, UiTextArea};

/// The layers that one draw of the interface pass draws, in draw order.
pub(crate) struct UiDrawSet<'a> {
    pub(crate) layers: Vec<UiSetLayer<'a>>,
}

/// A layer of a draw set: all its graphics, and the texts of it that the draw draws.
#[derive(Clone)]
pub(crate) struct UiSetLayer<'a> {
    pub(crate) graphics: &'a [UiGraphic],
    /// The texts of the layer, or a subset that a later draw site picks, such as the texts of
    /// one emissive value.
    pub(crate) texts: Cow<'a, [UiTextArea]>,
    /// The shaped text in the namespace of the layer.
    pub(crate) buffers: &'a HashMap<ElementId, Arc<glyphon::Buffer>>,
}

impl<'a> UiDrawSet<'a> {
    /// All layers of the interface with all their texts, and the overlay last.
    pub(crate) fn all(ui: &'a UiFrameDesc) -> Self {
        Self {
            layers: ui
                .layers()
                .map(|(layer, buffers)| UiSetLayer {
                    graphics: &layer.graphics,
                    texts: Cow::Borrowed(&layer.texts),
                    buffers,
                })
                .collect(),
        }
    }

    pub(crate) fn has_text(&self) -> bool {
        self.layers.iter().any(|layer| !layer.texts.is_empty())
    }
}
