use std::collections::HashMap;

use cosmic_text::Buffer;

use crate::{ElementId, UiRect};

/// The result of a layout: the rectangle of each element in physical pixels, and the shaped text of each text element.
pub(crate) struct LaidOut {
    pub(crate) rects: HashMap<ElementId, UiRect>,
    pub(crate) texts: HashMap<ElementId, Buffer>,
}
