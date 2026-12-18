//! Tests that `emitting`, `playing` and the actions of `Particles` control the spawn.

mod common;

use common::{ParticleApp, STEP};
use phi_scene::Particles;
use serde_json::{json, Value};

fn particles(app: &mut ParticleApp) -> &mut Particles {
    app.app
        .world
        .get_component_mut::<Particles>(app.entity)
        .unwrap()
}

fn count(app: &ParticleApp, emitter: usize) -> usize {
    app.emitter(emitter).store().len()
}

fn sparks(fields: Value) -> Value {
    let mut emitter = json!({
        "name": "sparks", "lifetime": 0.5, "rate": 64, "bursts": [{ "time": 0, "count": 4 }],
    });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    emitter
}

#[test]
fn an_emitter_that_is_not_emitting_spawns_nothing() {
    let mut app = ParticleApp::new(sparks(json!({ "emitting": false })));
    app.step(16, STEP);
    assert_eq!(count(&app, 0), 0);
}

#[test]
fn an_effect_that_is_not_playing_spawns_nothing_and_its_particles_age() {
    let mut app = ParticleApp::new(sparks(json!({ "lifetime": 1 })));
    app.step(16, STEP);
    assert_eq!(count(&app, 0), 16 + 4);
    particles(&mut app).playing = false;
    app.step(16, STEP);
    assert_eq!(count(&app, 0), 16 + 4);
    app.step(64, STEP);
    assert_eq!(count(&app, 0), 0);
}

#[test]
fn a_burst_action_spawns_its_count_at_the_end_of_the_next_step() {
    let mut app = ParticleApp::with_emitters(
        &[
            sparks(json!({ "emitting": false })),
            sparks(json!({ "name": "smoke", "emitting": false })),
        ],
        Some(7),
    );
    particles(&mut app).burst("smoke", 3);
    app.step(1, STEP);
    assert_eq!(count(&app, 0), 0);
    assert_eq!(app.emitter(1).store().ages(), [0.0; 3]);
    app.step(1, STEP);
    assert_eq!(count(&app, 1), 3);
}

#[test]
fn a_burst_action_keeps_max() {
    let mut app = ParticleApp::new(sparks(json!({ "emitting": false, "max": 2, "bursts": [] })));
    particles(&mut app).burst("sparks", 5);
    app.step(1, STEP);
    assert_eq!(count(&app, 0), 2);
}

#[test]
fn a_clear_action_removes_the_live_particles() {
    let mut app = ParticleApp::new(sparks(json!({})));
    app.step(8, STEP);
    particles(&mut app).clear();
    app.step(1, STEP);
    assert_eq!(count(&app, 0), 1);
}

#[test]
fn the_simulation_takes_each_action_once() {
    let mut app = ParticleApp::new(sparks(json!({ "emitting": false })));
    particles(&mut app).burst("sparks", 2);
    app.step(1, STEP);
    assert!(particles(&mut app).take_actions().is_empty());
    app.step(1, STEP);
    assert_eq!(count(&app, 0), 2);
}
