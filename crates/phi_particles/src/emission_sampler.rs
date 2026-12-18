//! The ring sampler copies the `EMISSION_SHAPE_RING` case of Godot 4.5
//! `scene/3d/cpu_particles_3d.cpp` (MIT, Copyright (c) 2014-present Godot Engine contributors),
//! with no height and no cone.

use std::f32::consts::TAU;

use phi_core::Vec3;
use phi_scene::EmissionShape;

use crate::ParticleRng;

/// A start position in the space of the emitter. `axis` has a length of 1.
pub(crate) fn sample_shape(shape: EmissionShape, axis: Vec3, rng: &mut ParticleRng) -> Vec3 {
    match shape {
        EmissionShape::Ring { radius, thickness } => ring(radius, thickness, axis, rng),
        _ => Vec3::ZERO,
    }
}

/// Uniform over the area from `radius - thickness` to `radius`, in the plane normal to `axis`.
fn ring(radius: f32, thickness: f32, axis: Vec3, rng: &mut ParticleRng) -> Vec3 {
    let angle = rng.next_f32() * TAU;
    let inner = radius - thickness;
    let distance = (rng.next_f32() * (radius * radius - inner * inner) + inner * inner).sqrt();
    let start = Vec3::X
        .cross(axis)
        .try_normalize()
        .unwrap_or_else(|| Vec3::Y.cross(axis).normalize());
    (start * libm::cosf(angle) + axis.cross(start) * libm::sinf(angle)) * distance
}
