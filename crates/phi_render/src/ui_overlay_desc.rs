use std::collections::HashMap;
use std::sync::Arc;

use cosmic_text::Buffer;
use phi_ui::{DrawLayer, ElementId};

/// A layer drawn above the game's UI, with its own shaped text and element IDs.
#[derive(Debug, Clone)]
pub struct UiOverlayDesc {
    pub layer: DrawLayer,
    pub texts: HashMap<ElementId, Arc<Buffer>>,
}
