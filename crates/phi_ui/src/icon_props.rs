use serde::{Deserialize, Serialize};

use crate::{IconShape, UiColor};

/// The properties of an icon. The size is in UI units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconProps {
    pub shape: IconShape,
    pub size: f32,
    pub color: UiColor,
}
