//! Tests that an emitter on a 2D entity uses `x` and `y`, with `axis` always Z.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_core::{Transform2D, Vec3};
use serde_json::{json, Value};

/// 256 particles from an emitter with the given fields on a 2D entity.
fn emitter_2d(transform: Transform2D, fields: Value) -> ParticleApp {
    let base = json!({ "name": "sparks", "lifetime": 10, "rate": 256 });
    let mut app = ParticleApp::new(merged(base, fields));
    app.app.world.insert_component(app.entity, transform);
    app.step(64, STEP);
    app
}

fn positions(emission_shape: Value) -> Vec<Vec3> {
    let app = emitter_2d(
        Transform2D::default(),
        json!({ "axis": [1, 1, 0], "emission_shape": emission_shape }),
    );
    let positions = app.emitter(0).store().positions().to_vec();
    assert_eq!(positions.len(), 256);
    assert!(positions.iter().all(|position| position.z == 0.0));
    positions
}

#[test]
fn a_2d_point_is_the_origin() {
    let positions = positions(json!({ "kind": "point" }));
    assert!(positions.iter().all(|position| *position == Vec3::ZERO));
}

#[test]
fn a_2d_sphere_is_a_uniform_disc() {
    let positions = positions(json!({ "kind": "sphere", "radius": 2 }));
    assert!(positions.iter().all(|p| p.length() <= 2.0 + 1e-5));
    // A quarter of the area of a disc is in the inner half of its radius.
    let inner = positions.iter().filter(|p| p.length() < 1.0).count();
    assert!(
        (40..=88).contains(&inner),
        "{inner} of 256 in the inner half"
    );
    assert!(positions.iter().any(|p| p.y > 1.5));
    assert!(positions.iter().any(|p| p.x < -1.5));
}

#[test]
fn a_2d_sphere_surface_is_a_circle() {
    let positions = positions(json!({ "kind": "sphere_surface", "radius": 2 }));
    assert!(positions.iter().all(|p| (p.length() - 2.0).abs() < 1e-5));
    assert!(positions.iter().any(|p| p.y > 1.9));
    assert!(positions.iter().any(|p| p.y < -1.9));
}

#[test]
fn a_2d_box_is_a_rectangle() {
    let positions = positions(json!({ "kind": "box", "extents": [1, 2, 3] }));
    assert!(positions
        .iter()
        .all(|p| p.x.abs() <= 1.0 && p.y.abs() <= 2.0));
    assert!(positions.iter().any(|p| p.x > 0.8 && p.y > 1.6));
}

#[test]
fn a_2d_ring_lies_in_the_screen_plane() {
    let positions = positions(json!({ "kind": "ring", "radius": 2, "thickness": 0.5 }));
    assert!(positions
        .iter()
        .all(|p| (1.5 - 1e-5..=2.0 + 1e-5).contains(&p.length())));
    assert!(positions.iter().any(|p| p.y > 1.5));
    assert!(positions.iter().any(|p| p.x < -1.5));
}

#[test]
fn a_2d_spread_stays_in_the_screen_plane() {
    let app = emitter_2d(
        Transform2D::default(),
        json!({ "direction": [0, 1, 1], "spread_degrees": 30, "speed": 2 }),
    );
    let velocities = app.emitter(0).store().velocities();
    for velocity in velocities {
        assert_eq!(velocity.z, 0.0);
        assert!((velocity.length() - 2.0).abs() < 1e-5, "{velocity}");
        assert!(velocity.angle_between(Vec3::Y).to_degrees() <= 30.0 + 1e-3);
    }
    assert!(velocities.iter().any(|v| v.x > 0.8));
    assert!(velocities.iter().any(|v| v.x < -0.8));
}

#[test]
fn forces_on_a_2d_entity_stay_in_the_screen_plane_and_turn_around_z() {
    let app = emitter_2d(
        Transform2D::default(),
        json!({
            "direction": [1, 0], "speed": 1, "axis": [1, 0, 0],
            "gravity": [0, -1, 5], "tangential_acceleration": 2,
        }),
    );
    let store = app.emitter(0).store();
    assert!(store.positions().iter().all(|p| p.z == 0.0));
    assert!(store.velocities().iter().all(|v| v.z == 0.0));
    // Z x X is Y, so the oldest particle turned up against the gravity of -1.
    assert!(store.velocities()[0].y > 0.0, "{:?}", store.velocities()[0]);
}

#[test]
fn a_2d_world_emitter_reads_its_2d_transform() {
    let app = emitter_2d(
        Transform2D::from_xy(3.0, 4.0).with_scale(2.0, 1.0),
        json!({
            "space": "world",
            "emission_shape": { "kind": "ring", "radius": 1, "thickness": 0 },
        }),
    );
    for position in app.emitter(0).store().positions() {
        let ellipse = ((position.x - 3.0) / 2.0).powi(2) + (position.y - 4.0).powi(2);
        assert!(
            (ellipse - 1.0).abs() < 1e-5,
            "{position} is not on the ellipse"
        );
        assert_eq!(position.z, 0.0);
    }
}
