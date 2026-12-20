use crate::{FaceStyle, FontPath};

/// One face of a project font file.
#[derive(Debug, Clone, PartialEq)]
pub struct FontFace {
    pub path: FontPath,
    pub family: String,
    pub weight: u16,
    pub style: FaceStyle,
    /// The width class of the face, from 1 (ultra-condensed) to 9 (ultra-expanded). 5 is normal.
    pub stretch: u16,
    /// The height of a capital letter, as a part of the em size.
    pub cap_height: f32,
    /// The distance from one line to the next, as a part of the em size.
    pub line_spacing: f32,
}
