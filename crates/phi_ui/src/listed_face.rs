use serde::Serialize;

use crate::{FaceStyle, FontFace, FontPath};

/// A face that interface text can use, as `ui.fonts` lists it. An engine face has no path.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListedFace {
    pub path: Option<FontPath>,
    pub family: String,
    pub weight: u16,
    pub style: FaceStyle,
    pub stretch: u16,
    pub cap_height: f32,
}

impl From<&FontFace> for ListedFace {
    fn from(face: &FontFace) -> Self {
        Self {
            path: Some(face.path.clone()),
            family: face.family.clone(),
            weight: face.weight,
            style: face.style,
            stretch: face.stretch.to_number(),
            cap_height: face.cap_height,
        }
    }
}
