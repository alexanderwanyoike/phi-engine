use serde::{Deserialize, Serialize};

use crate::UiColor;

/// A stroke of the glyph curves under the letters. It does not change the layout.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextOutline {
    /// The width outside the letters in UI units, above 0 and not more than `MAX_WIDTH`.
    pub width: f32,
    pub color: UiColor,
}

impl TextOutline {
    pub const MAX_WIDTH: f32 = 16.0;

    /// Gives the reason why the values do not make an outline.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        if !(self.width > 0.0 && self.width <= Self::MAX_WIDTH) {
            Err("outline width needs a value above 0 and up to 16 UI units, such as 4")
        } else if !<[f32; 4]>::from(self.color).into_iter().all(f32::is_finite) {
            Err("outline color must be finite")
        } else {
            Ok(())
        }
    }
}
