//! Tests that an emitter spawns, ages and removes particles at fixed steps.

mod common;

use common::{ParticleApp, STEP};
use serde_json::json;

/// The live particles of the first emitter.
fn count(app: &ParticleApp) -> usize {
    app.emitter(0).store().len()
}

#[test]
fn emitter_spawns_rate_particles_each_second() {
    let mut app = ParticleApp::new(json!({ "name": "sparks", "lifetime": 5, "rate": 16 }));
    app.step(64, STEP);
    assert_eq!(count(&app), 16);
    app.step(32, STEP);
    assert_eq!(count(&app), 24);
}

#[test]
fn a_particle_goes_when_its_age_reaches_its_lifetime() {
    // One particle each 4 steps, and each particle lives 16 steps.
    let mut app = ParticleApp::new(json!({ "name": "sparks", "lifetime": 0.25, "rate": 16 }));
    app.step(128, STEP);
    let store = app.emitter(0).store();
    assert_eq!(store.len(), 4);
    assert!(store.ages().iter().all(|age| *age < 0.25), "{store:?}");
    assert!(store.lifetimes().iter().all(|lifetime| *lifetime == 0.25));
}

#[test]
fn the_store_never_holds_more_than_max() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 5, "rate": 1000, "max": 8,
    }));
    for _ in 0..10 {
        app.step(1, STEP);
        assert!(count(&app) <= 8);
    }
    assert_eq!(count(&app), 8);
}
