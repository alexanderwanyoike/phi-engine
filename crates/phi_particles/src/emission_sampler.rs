//! The samplers copy the emission shapes of Godot 4.5 `scene/3d/cpu_particles_3d.cpp` (MIT,
//! Copyright (c) 2014-present Godot Engine contributors). The ring has no height and no cone.
//! Godot lerps the sphere from its centre, so Phi takes the cube root for a uniform ball, and
//! the square root for a uniform disc in 2D.

use std::f32::consts::TAU;

use phi_core::Vec3;
use phi_scene::EmissionShape;

use crate::ParticleRng;

/// A start position in the space of the emitter. `axis` has a length of 1.
pub(crate) fn sample_shape(shape: EmissionShape, axis: Vec3, rng: &mut ParticleRng) -> Vec3 {
    match shape {
        EmissionShape::Point => Vec3::ZERO,
        EmissionShape::Sphere { radius } => {
            sphere_surface(radius, rng) * libm::cbrtf(rng.next_f32())
        }
        EmissionShape::SphereSurface { radius } => sphere_surface(radius, rng),
        EmissionShape::Box { extents } => {
            let mut corner = || rng.next_f32() * 2.0 - 1.0;
            Vec3::new(corner(), corner(), corner()) * extents
        }
        EmissionShape::Ring { radius, thickness } => ring(radius, thickness, axis, rng),
    }
}

/// A start position for an emitter on a 2D entity. A sphere is a disc, a box is a rectangle
/// and a ring lies in the screen plane.
pub(crate) fn sample_shape_2d(shape: EmissionShape, rng: &mut ParticleRng) -> Vec3 {
    match shape {
        EmissionShape::Point => Vec3::ZERO,
        EmissionShape::Sphere { radius } => circle(radius, rng) * rng.next_f32().sqrt(),
        EmissionShape::SphereSurface { radius } => circle(radius, rng),
        EmissionShape::Box { extents } => {
            let mut corner = || rng.next_f32() * 2.0 - 1.0;
            Vec3::new(corner() * extents.x, corner() * extents.y, 0.0)
        }
        EmissionShape::Ring { radius, thickness } => ring(radius, thickness, Vec3::Z, rng),
    }
}

fn circle(radius: f32, rng: &mut ParticleRng) -> Vec3 {
    let angle = rng.next_f32() * TAU;
    Vec3::new(libm::cosf(angle), libm::sinf(angle), 0.0) * radius
}

/// Uniform on the sphere, from a uniform height and angle (Archimedes).
fn sphere_surface(radius: f32, rng: &mut ParticleRng) -> Vec3 {
    let height = rng.next_f32() * 2.0 - 1.0;
    let angle = rng.next_f32() * TAU;
    let across = radius * (1.0 - height * height).sqrt();
    Vec3::new(
        across * libm::cosf(angle),
        across * libm::sinf(angle),
        radius * height,
    )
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
