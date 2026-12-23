use serde::{Deserialize, Serialize};

/// The size of the game window in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

impl WindowSize {
    /// The largest width and height. A GPU of a desktop computer has no larger surface.
    pub const MAX_SIDE: u32 = 16384;

    /// Whether a window can have this size.
    pub fn is_possible(self) -> bool {
        let sides = 1..=Self::MAX_SIDE;
        sides.contains(&self.width) && sides.contains(&self.height)
    }
}
