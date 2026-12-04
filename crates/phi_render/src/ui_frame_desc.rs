use std::collections::HashMap;
use std::sync::Arc;

use cosmic_text::Buffer;
use phi_ui::{ElementId, UiDrawList};

/// The interface of a frame: the draw list and the shaped text of its text areas.
#[derive(Debug, Clone, Default)]
pub struct UiFrameDesc {
    pub draw_list: UiDrawList,
    /// The shaped text of each text area that has text in `UiLayout`. The buffers are the
    /// buffers of the layout, so the extract step copies no text.
    pub texts: HashMap<ElementId, Arc<Buffer>>,
}
