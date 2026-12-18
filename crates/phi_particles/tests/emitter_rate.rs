//! Tests that an emitter spawns, ages and removes particles at fixed steps.

mod common;

use common::{ParticleApp, STEP};
use phi_particles::ParticleRng;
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

#[test]
fn the_particles_of_one_step_spread_their_birth_over_the_step() {
    let mut app = ParticleApp::new(json!({ "name": "sparks", "lifetime": 5, "rate": 256 }));
    app.step(1, STEP);
    assert_eq!(
        app.emitter(0).store().ages(),
        [3.0 / 256.0, 2.0 / 256.0, 1.0 / 256.0, 0.0]
    );
}

#[test]
fn a_burst_fires_in_the_step_that_starts_at_or_passes_its_time() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 5, "bursts": [{ "time": 0.25, "count": 5 }],
    }));
    app.step(16, STEP);
    assert_eq!(count(&app), 0);
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().ages(), [STEP; 5]);
    app.step(64, STEP);
    assert_eq!(count(&app), 5);
}

#[test]
fn a_burst_at_time_zero_fires_in_the_first_step() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 5, "bursts": [{ "time": 0, "count": 3 }],
    }));
    app.step(1, STEP);
    assert_eq!(count(&app), 3);
}

#[test]
fn duration_ends_the_emission() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 5, "rate": 16, "duration": 0.5,
        "bursts": [{ "time": 0, "count": 2 }],
    }));
    app.step(64, STEP);
    assert_eq!(count(&app), 8 + 2);
}

#[test]
fn loop_starts_a_new_cycle_at_the_end_of_the_duration() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 5, "rate": 16, "duration": 0.25, "loop": true,
        "bursts": [{ "time": 0, "count": 2 }],
    }));
    // Four cycles of 4 rate particles and one burst each.
    app.step(64, STEP);
    assert_eq!(count(&app), 4 * (4 + 2));
}

#[test]
fn a_particle_born_at_the_end_of_its_life_does_not_spawn_and_uses_its_seed() {
    // Four births in the step. Only the last one is younger than the lifetime.
    let mut app = ParticleApp::new(json!({ "name": "sparks", "lifetime": 0.001, "rate": 256 }));
    app.step(1, STEP);
    let store = app.emitter(0).store();
    assert_eq!(store.ages(), [0.0]);
    let emitter_seed = ParticleRng::hash(7);
    assert_eq!(store.seeds(), [ParticleRng::hash(emitter_seed + 3)]);
}
