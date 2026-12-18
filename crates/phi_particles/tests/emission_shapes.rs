//! Tests that each emission shape spawns particles in its volume or on its surface.

mod common;

use common::{ParticleApp, STEP};
use phi_core::Vec3;
use serde_json::{json, Value};

/// The positions of 256 particles with no speed, from an emitter with the given shape.
fn positions(emission_shape: Value) -> Vec<Vec3> {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 10, "rate": 256, "axis": [1, 1, 0],
        "emission_shape": emission_shape,
    }));
    app.step(64, STEP);
    app.emitter(0).store().positions().to_vec()
}

#[test]
fn ring_shape_spawns_in_plane_normal_to_axis() {
    let positions = positions(json!({ "kind": "ring", "radius": 2, "thickness": 0.5 }));
    let axis = Vec3::new(1.0, 1.0, 0.0).normalize();
    assert_eq!(positions.len(), 256);
    for position in &positions {
        assert!(
            position.dot(axis).abs() < 1e-5,
            "{position} is not in the plane"
        );
        let radius = position.length();
        assert!((1.5 - 1e-5..=2.0 + 1e-5).contains(&radius), "{position}");
    }
    assert!(positions.iter().any(|position| position.length() < 1.75));
    assert!(positions.iter().any(|position| position.z > 1.0));
    assert!(positions.iter().any(|position| position.z < -1.0));
}

#[test]
fn point_shape_spawns_at_the_origin() {
    let positions = positions(json!({ "kind": "point" }));
    assert!(positions.iter().all(|position| *position == Vec3::ZERO));
}

#[test]
fn sphere_shape_spawns_uniformly_in_the_ball() {
    let positions = positions(json!({ "kind": "sphere", "radius": 2 }));
    assert!(positions
        .iter()
        .all(|position| position.length() <= 2.0 + 1e-5));
    // An eighth of the volume of a ball is in the inner half of its radius. Godot lerps from
    // the centre, which puts half of the particles there.
    let inner = positions.iter().filter(|p| p.length() < 1.0).count();
    assert!(
        (16..=48).contains(&inner),
        "{inner} of 256 in the inner half"
    );
    assert!(positions.iter().any(|position| position.z > 1.5));
    assert!(positions.iter().any(|position| position.z < -1.5));
}

#[test]
fn sphere_surface_shape_spawns_on_the_sphere() {
    let positions = positions(json!({ "kind": "sphere_surface", "radius": 2 }));
    for position in &positions {
        assert!((position.length() - 2.0).abs() < 1e-5, "{position}");
    }
    assert!(positions.iter().any(|position| position.z > 1.5));
    assert!(positions.iter().any(|position| position.z < -1.5));
}

#[test]
fn box_shape_spawns_in_the_box() {
    let extents = Vec3::new(1.0, 2.0, 3.0);
    let positions = positions(json!({ "kind": "box", "extents": [1, 2, 3] }));
    assert!(positions
        .iter()
        .all(|position| position.abs().cmple(extents).all()));
    for corner in [extents, -extents] {
        let near = |axis: usize| {
            positions
                .iter()
                .any(|position| (position[axis] - corner[axis]).abs() < 0.2 * extents[axis])
        };
        assert!((0..3).all(near), "no particle near {corner}");
    }
}
