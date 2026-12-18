//! Tests that each emission shape spawns particles in its volume or on its surface.

mod common;

use common::{ParticleApp, STEP};
use phi_core::Vec3;
use serde_json::{json, Value};

/// The positions of 64 particles with no speed, from an emitter with the given shape.
fn positions(emission_shape: Value) -> Vec<Vec3> {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 10, "rate": 64, "axis": [1, 1, 0],
        "emission_shape": emission_shape,
    }));
    app.step(64, STEP);
    app.emitter(0).store().positions().to_vec()
}

#[test]
fn ring_shape_spawns_in_plane_normal_to_axis() {
    let positions = positions(json!({ "kind": "ring", "radius": 2, "thickness": 0.5 }));
    let axis = Vec3::new(1.0, 1.0, 0.0).normalize();
    assert_eq!(positions.len(), 64);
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
