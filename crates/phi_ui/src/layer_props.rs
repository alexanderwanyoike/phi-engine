use phi_core::Vec2;
use serde::{Deserialize, Serialize};

use crate::Anchor;

/// The properties of a layer, the root of an element tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerProps {
    pub anchor: Anchor,
    /// A move from the anchor, in UI units.
    pub offset: Vec2,
    /// Layers with a higher order draw over layers with a lower order.
    pub order: i32,
    /// A visible modal layer keeps the focus.
    pub modal: bool,
    pub visible: bool,
    /// The layer draws into the scene before bloom, so its bright pixels glow. It draws under
    /// all layers without bloom.
    #[serde(default)]
    pub bloom: bool,
}

impl Default for LayerProps {
    fn default() -> Self {
        Self {
            anchor: Anchor::default(),
            offset: Vec2::ZERO,
            order: 0,
            modal: false,
            visible: true,
            bloom: false,
        }
    }
}
