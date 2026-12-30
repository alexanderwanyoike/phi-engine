//! The edges of the cloth in the debug view, and the colour of their lines.

use phi_core::Color;

/// An edge of the grid of a piece of cloth between two particles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClothEdge {
    /// Both particles are in the pinned rows. A wrong `columns` with the right number of bones
    /// passes the checks, and these rows then show the wrong grid first.
    Pinned,
    Free,
}

impl ClothEdge {
    /// A light and a dark yellow green, which the tests tell apart from each kind of collider and
    /// from the joints, also with protanopia or deuteranopia.
    pub(crate) fn colour(self) -> Color {
        let [red, green, blue] = match self {
            Self::Pinned => [220, 240, 140],
            Self::Free => [140, 160, 80],
        }
        .map(|channel: u8| f32::from(channel) / 255.0);
        Color::from_srgba(red, green, blue, 1.0)
    }
}
