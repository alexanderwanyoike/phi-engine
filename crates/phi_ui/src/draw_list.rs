use crate::{DrawLayer, UiLayout, UiTree};

/// The resource that tells the renderer what to draw: the visible layers, from the lowest draw order to the highest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiDrawList {
    pub layers: Vec<DrawLayer>,
}

impl UiDrawList {
    /// Makes the draw list from a tree and its layout. `scale` is the scale of that layout.
    pub fn build(_tree: &UiTree, _layout: &UiLayout, _scale: f32) -> Self {
        Self::default()
    }
}
