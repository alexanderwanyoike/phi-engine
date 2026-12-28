use phi_core::{Quat, Vec2, Vec3};

/// A rotation `R` below a mirror `M` is the rotation `M R M` above it, because `M` is its own
/// inverse. So the function is also its own inverse. Signs of plus one keep each bit.
pub fn mirrored_rotation(signs: Vec3, rotation: Quat) -> Quat {
    let axis = rotation.xyz() * signs * signs.element_product();
    Quat::from_xyzw(axis.x, axis.y, axis.z, rotation.w)
}

/// A mirror on one axis turns an angle below it to the other side. Mirrors on both axes are a half
/// turn, which keeps the side. The function is its own inverse.
pub fn mirrored_angle(signs: Vec2, angle: f32) -> f32 {
    signs.x * signs.y * angle
}
