use phi_core::Vec2;
use phi_scene::ColliderShape2D;
use rapier2d::geometry::SharedShape;

/// `None` for a polygon, because the 2D physics does not support polygons yet.
pub(crate) fn shape(shape: &ColliderShape2D, scale: Vec2) -> Option<SharedShape> {
    let size = scale.abs();
    match *shape {
        ColliderShape2D::Rectangle { half_extents } => {
            let half = half_extents * size;
            Some(SharedShape::cuboid(half.x, half.y))
        }
        ColliderShape2D::Circle { radius } => Some(SharedShape::ball(radius * size.max_element())),
        ColliderShape2D::Capsule { radius, height } => {
            let radius = radius * size.x;
            Some(SharedShape::capsule_y(
                (height * size.y * 0.5 - radius).max(0.0),
                radius,
            ))
        }
        ColliderShape2D::Polygon { .. } => None,
    }
}
