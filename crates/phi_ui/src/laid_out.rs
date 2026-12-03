use std::collections::HashMap;

use cosmic_text::Buffer;

use crate::{ElementId, UiRect};

/// The result of a layout. It has the rectangle of each element and of the value part of each
/// control in physical pixels, and the shaped text of each text element and choice.
#[derive(Default)]
pub(crate) struct LaidOut {
    pub(crate) rects: HashMap<ElementId, UiRect>,
    pub(crate) parts: HashMap<ElementId, UiRect>,
    pub(crate) texts: HashMap<ElementId, Buffer>,
}
