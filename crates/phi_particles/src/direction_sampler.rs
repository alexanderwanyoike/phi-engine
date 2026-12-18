use std::f32::consts::TAU;

use phi_core::{Vec2, Vec3};

use crate::ParticleRng;

/// A direction of length 1 in the cone of `spread_degrees` around `direction`, uniform over the
/// cap of the sphere. `direction` has a length of 1.
///
/// The frame around `direction` copies the spread of Godot 4.5 `scene/3d/cpu_particles_3d.cpp`
/// (MIT, Copyright (c) 2014-present Godot Engine contributors). Godot turns by two angles of up
/// to `spread` each, which goes out of the cone at the corners, so the angles here come from
/// the cap.
pub(crate) fn sample_direction(
    direction: Vec3,
    spread_degrees: f32,
    rng: &mut ParticleRng,
) -> Vec3 {
    let cos_spread = libm::cosf(spread_degrees.to_radians());
    let cos_angle = 1.0 - rng.next_f32() * (1.0 - cos_spread);
    let sin_angle = (1.0 - cos_angle * cos_angle).max(0.0).sqrt();
    let turn = rng.next_f32() * TAU;
    let binormal = Vec3::Y.cross(direction).try_normalize().unwrap_or(Vec3::Z);
    let normal = binormal.cross(direction);
    direction * cos_angle + (binormal * libm::cosf(turn) + normal * libm::sinf(turn)) * sin_angle
}

/// A direction of length 1 in the screen plane, up to `spread_degrees` to each side of
/// `direction`, as the spread of Godot 4.5 `scene/2d/cpu_particles_2d.cpp` (MIT, Copyright (c)
/// 2014-present Godot Engine contributors). A direction with no `x` and no `y` points along `x`,
/// as the angle of a zero vector is 0 in Godot.
pub(crate) fn sample_direction_2d(
    direction: Vec3,
    spread_degrees: f32,
    rng: &mut ParticleRng,
) -> Vec3 {
    let base = direction.truncate().try_normalize().unwrap_or(Vec2::X);
    let angle = (rng.next_f32() * 2.0 - 1.0) * spread_degrees.to_radians();
    let (sin, cos) = (libm::sinf(angle), libm::cosf(angle));
    Vec3::new(
        base.x * cos - base.y * sin,
        base.x * sin + base.y * cos,
        0.0,
    )
}
