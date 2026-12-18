//! Tests that a pause holds the particles and that an effect goes with its entity.

mod common;

use common::{ParticleApp, STEP};
use phi_core::{PauseReason, Time};
use phi_particles::ParticleWorld;
use phi_scene::Particles;
use serde_json::json;

fn sparks() -> ParticleApp {
    ParticleApp::new(json!({
        "name": "sparks", "lifetime": [0.1, 0.5], "rate": 64,
        "bursts": [{ "time": 0.25, "count": 4 }],
    }))
}

fn has_instance(app: &ParticleApp) -> bool {
    app.app
        .world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(app.entity)
        .is_some()
}

#[test]
fn no_particle_ages_or_spawns_while_the_game_is_paused() {
    let mut app = sparks();
    app.step(10, STEP);
    let before = app.emitter(0).store().clone();
    app.app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);
    app.step(30, STEP);
    assert_eq!(app.emitter(0).store(), &before);
    app.app.world.get_resource_mut::<Time>().unwrap().paused = None;
    app.step(1, STEP);
    assert_ne!(app.emitter(0).store(), &before);
}

#[test]
fn the_effect_goes_in_the_step_in_which_its_entity_goes() {
    let mut app = sparks();
    app.step(4, STEP);
    assert!(has_instance(&app));
    app.app.world.despawn(app.entity);
    app.step(1, STEP);
    assert!(!has_instance(&app));
}

#[test]
fn the_effect_goes_in_the_step_in_which_its_component_goes() {
    let mut app = sparks();
    app.step(4, STEP);
    app.app.world.remove_component::<Particles>(app.entity);
    app.step(1, STEP);
    assert!(!has_instance(&app));
}
