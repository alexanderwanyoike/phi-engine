//! The overlap test of two colliders at rest, for the parts of a rig.

use phi_core::{Transform3D, Vec3};
use phi_scene::{Collider3D, ColliderShape3D};

use super::rest_overlap::colliders_overlap;

fn sphere(offset: Vec3) -> Collider3D {
    Collider3D {
        shape: ColliderShape3D::Sphere { radius: 0.5 },
        offset,
        ..Default::default()
    }
}

fn at(x: f32) -> Transform3D {
    Transform3D::from_xyz(x, 0.0, 0.0)
}

/// Two spheres of radius 0.5, with `gap` between them, below a root with the scale `scale`.
fn overlap_with_gap(gap: f32, scale: Vec3) -> bool {
    let root = Transform3D::default().with_scale(scale);
    let ball = sphere(Vec3::ZERO);
    colliders_overlap((&ball, &[root, at(0.0)]), (&ball, &[root, at(1.0 + gap)]))
}

#[test]
fn shapes_that_overlap_touch_or_are_nearer_than_the_prediction_distance_overlap() {
    for gap in [-0.3, 0.0, 0.01] {
        assert!(overlap_with_gap(gap, Vec3::ONE), "{gap}");
    }
    assert!(!overlap_with_gap(0.03, Vec3::ONE));
}

#[test]
fn the_prediction_distance_is_in_the_world_after_the_scale() {
    assert!(!overlap_with_gap(0.03, Vec3::ONE));
    assert!(overlap_with_gap(0.03, Vec3::splat(0.5)));
}

#[test]
fn a_mirror_moves_the_offset_of_a_shape() {
    let mirror = Transform3D::default().with_scale(Vec3::new(-1.0, 1.0, 1.0));
    let moved = sphere(Vec3::X);
    let ball = sphere(Vec3::ZERO);
    let mirrored = [mirror, Transform3D::default()];
    assert!(colliders_overlap((&moved, &mirrored), (&ball, &[at(-1.0)])));
    assert!(!colliders_overlap((&moved, &mirrored), (&ball, &[at(1.0)])));
    assert!(colliders_overlap((&moved, &[at(0.0)]), (&ball, &[at(1.0)])));
}
