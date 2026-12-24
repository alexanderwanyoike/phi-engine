use phi_core::Vec3;
use phi_scene::ColliderShape3D;
use rapier3d::geometry::SharedShape;

/// A 3D shape always exists. The `Option` is for the 2D polygon.
pub(crate) fn shape(shape: &ColliderShape3D, scale: Vec3) -> Option<SharedShape> {
    let size = scale.abs();
    let horizontal = size.x.max(size.z);
    Some(match *shape {
        ColliderShape3D::Box { half_extents } => {
            let half = half_extents * size;
            SharedShape::cuboid(half.x, half.y, half.z)
        }
        ColliderShape3D::Sphere { radius } => SharedShape::ball(radius * size.max_element()),
        ColliderShape3D::Capsule { radius, height } => {
            let radius = radius * horizontal;
            SharedShape::capsule_y((height * size.y * 0.5 - radius).max(0.0), radius)
        }
        ColliderShape3D::Cylinder { radius, height } => {
            SharedShape::cylinder(height * size.y * 0.5, radius * horizontal)
        }
    })
}

/// True if a collider that was made at the first scale also has the correct shape at the second
/// scale. It has no tolerance, because that would change the recorded 3D games.
pub(crate) fn same_shape(_shape: &ColliderShape3D, made: Vec3, now: Vec3) -> bool {
    made == now
}
