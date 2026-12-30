use phi_core::Vec2;
use phi_scene::{Collider2D, ColliderShape2D};

/// A collider 1 unit wide and high, so its area is 1.
pub(super) fn unit_square() -> Collider2D {
    Collider2D {
        shape: ColliderShape2D::Rectangle {
            half_extents: Vec2::splat(0.5),
        },
        ..Default::default()
    }
}
