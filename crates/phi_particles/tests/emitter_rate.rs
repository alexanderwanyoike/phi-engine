//! Tests that an emitter spawns, ages and removes particles at fixed steps.

mod common;

use common::{count, ParticleApp, STEP};
use serde_json::json;

#[test]
fn emitter_spawns_rate_particles_each_second() {
    let mut app = ParticleApp::new(json!({ "name": "sparks", "lifetime": 5, "rate": 16 }));
    app.step(64, STEP);
    assert_eq!(count(&app), 16);
    app.step(32, STEP);
    assert_eq!(count(&app), 24);
}
