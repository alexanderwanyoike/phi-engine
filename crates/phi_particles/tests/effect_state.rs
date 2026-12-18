//! Tests that `ParticlesState` gives the state of an effect and that `finished` follows the
//! end rule of the Particles HLDD.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_scene::{EmitterStatus, Particles, ParticlesState};
use serde_json::{json, Value};

fn app(fields: Value) -> ParticleApp {
    ParticleApp::new(merged(
        json!({ "name": "sparks", "lifetime": 0.25, "rate": 64 }),
        fields,
    ))
}

fn state(app: &ParticleApp) -> &ParticlesState {
    app.app
        .world
        .get_component::<ParticlesState>(app.entity)
        .expect("the entity has a ParticlesState")
}

fn particles(app: &mut ParticleApp) -> &mut Particles {
    let entity = app.entity;
    app.app
        .world
        .get_component_mut::<Particles>(entity)
        .unwrap()
}

#[test]
fn the_state_gives_playing_finished_and_each_emitter() {
    let mut app = ParticleApp::with_emitters(
        &[
            json!({ "name": "sparks", "lifetime": 1, "rate": 64 }),
            json!({ "name": "smoke", "lifetime": 1, "emitting": false }),
        ],
        Some(7),
    );
    app.step(4, STEP);
    assert_eq!(
        *state(&app),
        ParticlesState {
            playing: true,
            finished: false,
            emitters: vec![
                EmitterStatus {
                    name: "sparks".into(),
                    emitting: true,
                    count: 4
                },
                EmitterStatus {
                    name: "smoke".into(),
                    emitting: false,
                    count: 0
                },
            ],
        }
    );
    assert_eq!(app.emitter(0).store().len(), 4);
}

#[test]
fn an_effect_finishes_when_its_duration_ended_and_no_particle_lives() {
    let mut app = app(json!({ "duration": 0.25 }));
    app.step(24, STEP);
    assert!(!state(&app).finished);
    app.step(8, STEP);
    assert!(state(&app).finished);
}

#[test]
fn a_looping_effect_does_not_finish() {
    let mut app = app(json!({ "duration": 0.25, "loop": true }));
    app.step(64, STEP);
    assert!(!state(&app).finished);
}

#[test]
fn an_effect_that_does_not_play_finishes_when_no_particle_lives() {
    let mut app = app(json!({}));
    app.step(4, STEP);
    particles(&mut app).playing = false;
    app.step(1, STEP);
    assert!(!state(&app).finished);
    assert!(!state(&app).playing);
    app.step(16, STEP);
    assert!(state(&app).finished);
}

#[test]
fn an_emitter_that_does_not_emit_cannot_spawn_again() {
    let app_state = {
        let mut app = app(json!({ "emitting": false }));
        app.step(1, STEP);
        state(&app).clone()
    };
    assert!(app_state.finished);
}

#[test]
fn an_effect_with_despawn_when_done_despawns_its_entity_when_it_finishes() {
    let mut app = app(json!({ "duration": 0.25 }));
    particles(&mut app).despawn_when_done = true;
    app.step(24, STEP);
    assert!(app.app.world.is_alive(app.entity));
    app.step(8, STEP);
    assert!(!app.app.world.is_alive(app.entity));
}
