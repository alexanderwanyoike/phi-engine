//! Tests that an emitter with `prewarm` starts with the particles of that time.

mod common;

use common::{ParticleApp, STEP};
use phi_core::{PauseReason, Time};
use phi_scene::Particles;
use serde_json::json;

fn prewarmed() -> ParticleApp {
    ParticleApp::new(json!({ "name": "sparks", "lifetime": 10, "rate": 30, "prewarm": 1 }))
}

fn set_playing(app: &mut ParticleApp, playing: bool) {
    let entity = app.entity;
    app.app
        .world
        .get_component_mut::<Particles>(entity)
        .unwrap()
        .playing = playing;
}

fn ages(app: &ParticleApp) -> Vec<f32> {
    app.emitter(0).store().ages().to_vec()
}

#[test]
fn an_emitter_with_prewarm_starts_with_the_particles_of_that_time() {
    let mut app = prewarmed();
    app.step(1, STEP);
    let ages = ages(&app);
    assert_eq!(ages.len(), 30);
    // The oldest particle spawned at the start of the prewarm, so it is about 1 s old.
    assert!(
        (ages[0] - (1.0 - 1.0 / 30.0 + STEP)).abs() < 1e-5,
        "{ages:?}"
    );
}

#[test]
fn an_effect_prewarms_when_it_plays_with_no_particles() {
    let mut app = prewarmed();
    set_playing(&mut app, false);
    app.step(1, STEP);
    assert!(ages(&app).is_empty());
    set_playing(&mut app, true);
    app.step(1, STEP);
    assert_eq!(ages(&app).len(), 30);
}

#[test]
fn an_effect_does_not_prewarm_again_while_it_has_particles() {
    let mut app = prewarmed();
    app.step(1, STEP);
    set_playing(&mut app, false);
    app.step(1, STEP);
    set_playing(&mut app, true);
    app.step(1, STEP);
    assert_eq!(ages(&app).len(), 30);
}

#[test]
fn an_effect_does_not_prewarm_while_the_game_is_paused() {
    let mut app = prewarmed();
    app.app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);
    app.step(1, STEP);
    assert!(ages(&app).is_empty());
    app.app.world.get_resource_mut::<Time>().unwrap().paused = None;
    app.step(1, STEP);
    assert_eq!(ages(&app).len(), 30);
}

#[test]
fn each_emitter_prewarms_again_when_its_own_store_became_empty() {
    let mut app = ParticleApp::with_emitters(
        &[
            json!({ "name": "sparks", "lifetime": 0.5, "rate": 30, "prewarm": 1 }),
            json!({ "name": "smoke", "lifetime": 10, "rate": 30, "prewarm": 1 }),
        ],
        Some(7),
    );
    app.step(1, STEP);
    set_playing(&mut app, false);
    app.step(40, STEP);
    assert!(app.emitter(0).store().is_empty());
    assert_eq!(app.emitter(1).store().len(), 30);
    set_playing(&mut app, true);
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 15);
    assert_eq!(app.emitter(1).store().len(), 30);
}
