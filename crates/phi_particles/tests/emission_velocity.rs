//! Tests that `direction`, `spread_degrees` and `speed` give the start velocities.

mod common;

use common::{ParticleApp, STEP};
use phi_core::Vec3;
use serde_json::{json, Value};

/// The velocities of 256 particles from an emitter with the given fields.
fn velocities(fields: Value) -> Vec<Vec3> {
    let mut emitter = json!({ "name": "sparks", "lifetime": 10, "rate": 256 });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    let mut app = ParticleApp::new(emitter);
    app.step(64, STEP);
    app.emitter(0).store().velocities().to_vec()
}

/// The angle from `direction` in degrees.
fn degrees_from(direction: Vec3, velocity: Vec3) -> f32 {
    velocity.angle_between(direction).to_degrees()
}

#[test]
fn speed_with_no_spread_goes_along_the_direction() {
    let velocities = velocities(json!({ "direction": [2, 0, 0], "speed": 3 }));
    assert_eq!(velocities.len(), 256);
    assert!(velocities
        .iter()
        .all(|velocity| *velocity == Vec3::new(3.0, 0.0, 0.0)));
}

#[test]
fn spread_and_speed_give_velocities_in_the_cone_around_direction() {
    let direction = Vec3::new(0.0, 1.0, 1.0).normalize();
    let velocities = velocities(json!({
        "direction": [0, 1, 1], "spread_degrees": 30, "speed": [2, 4],
    }));
    for velocity in &velocities {
        assert!(
            degrees_from(direction, *velocity) <= 30.0 + 1e-3,
            "{velocity}"
        );
        assert!(
            (2.0 - 1e-5..=4.0 + 1e-5).contains(&velocity.length()),
            "{velocity}"
        );
    }
    assert!(velocities
        .iter()
        .any(|v| degrees_from(direction, *v) > 25.0));
    assert!(velocities.iter().any(|v| v.length() < 2.5));
    assert!(velocities.iter().any(|v| v.length() > 3.5));
    // The cone goes around the direction on all sides.
    assert!(velocities.iter().any(|v| v.x > 0.5));
    assert!(velocities.iter().any(|v| v.x < -0.5));
}

#[test]
fn a_spread_of_180_degrees_goes_in_all_directions() {
    let velocities = velocities(json!({ "spread_degrees": 180, "speed": 1 }));
    assert!(velocities.iter().any(|v| v.y < -0.9));
    assert!(velocities.iter().any(|v| v.y > 0.9));
}
