//! Tests that an entity of a scene plays its effect with the values of its `particles` field.

mod common;

use common::{effect_app, EFFECT, STEP};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use phi_core::{App, Entity};
use phi_particles::{EmitterState, ParticleWorld};
use phi_scene::{load_scene_into_world, ParticlesState, SceneDocument};
use serde_json::{json, Value};

fn sparks() -> Value {
    json!({ "name": "sparks", "lifetime": 10, "rate": 64 })
}

/// Loads a scene with one entity for each `particles` value.
fn scene_app(particles: &[Value]) -> (App, Vec<Entity>) {
    let entities: Vec<Value> = particles
        .iter()
        .map(|particles| json!({ "particles": particles }))
        .collect();
    scene_app_with_entities(entities)
}

fn scene_app_with_entities(entities: Vec<Value>) -> (App, Vec<Entity>) {
    let mut app = effect_app(&[sparks()]);
    let document: SceneDocument =
        serde_json::from_value(json!({ "version": 21, "entities": entities })).unwrap();
    let spawned = load_scene_into_world(&mut app.world, &document).unwrap();
    (app, spawned)
}

fn emitter(app: &App, entity: Entity) -> &EmitterState {
    &app.world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(entity)
        .expect("the entity has an effect instance")
        .emitters()[0]
}

#[test]
fn a_scene_entity_plays_its_effect_with_the_patch_values() {
    let (mut app, entities) = scene_app(&[json!({
        "effect": EFFECT,
        "seed": 7,
        "emitters": { "sparks": { "rate": 128 } }
    })]);
    app.step_frames(4, STEP);
    let emitter = emitter(&app, entities[0]);
    assert_eq!(emitter.desc().rate, 128.0);
    assert_eq!(emitter.store().len(), 8);
}

fn stores_after_steps() -> Vec<phi_particles::ParticleStore> {
    let effect = json!({ "effect": EFFECT });
    let (mut app, entities) = scene_app(&[effect.clone(), effect]);
    app.step_frames(4, STEP);
    entities
        .iter()
        .map(|&entity| emitter(&app, entity).store().clone())
        .collect()
}

#[test]
fn with_no_seed_two_entities_get_other_seeds_and_a_run_repeats() {
    let first = stores_after_steps();
    assert_eq!(first[0].len(), 4);
    assert_ne!(first[0].seeds(), first[1].seeds());
    assert_eq!(first, stores_after_steps());
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Log {
    /// Runs `run` and gives the text that it logged.
    fn of(run: impl FnOnce()) -> String {
        let log = Self::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, run);
        let text = log.0.lock().unwrap().clone();
        String::from_utf8(text).unwrap()
    }
}

#[test]
fn an_unknown_emitter_in_a_scene_patch_is_an_error_in_the_log_and_the_state() {
    let (mut app, entities) = scene_app_with_entities(vec![json!({
        "name": "RiftSparks",
        "particles": { "effect": EFFECT, "seed": 7, "emitters": { "spark": { "rate": 8 } } }
    })]);
    let log = Log::of(|| app.step_frames(2, STEP));
    let message = format!(
        "RiftSparks (entity {}): {EFFECT} has no emitter \"spark\". It has sparks.",
        entities[0].to_u64()
    );
    let state = app
        .world
        .get_component::<ParticlesState>(entities[0])
        .unwrap();
    assert_eq!(state.error.as_deref(), Some(message.as_str()));
    assert_eq!(log.matches(&message).count(), 1, "{log}");
    assert_eq!(emitter(&app, entities[0]).store().len(), 2);
}

#[test]
fn a_patch_with_a_bad_value_is_an_error_and_the_emitter_keeps_its_file_values() {
    let (mut app, entities) = scene_app_with_entities(vec![json!({
        "name": "RiftSparks",
        "particles": { "effect": EFFECT, "seed": 7, "emitters": { "sparks": { "rate": -4 } } }
    })]);
    app.step_frames(2, STEP);
    let message = format!(
        "RiftSparks (entity {}): particles.emitters.sparks.rate: needs a value of 0 or more. It got -4.",
        entities[0].to_u64()
    );
    let state = app
        .world
        .get_component::<ParticlesState>(entities[0])
        .unwrap();
    assert_eq!(state.error.as_deref(), Some(message.as_str()));
    assert_eq!(emitter(&app, entities[0]).desc().rate, 64.0);
}

#[test]
fn a_patch_that_breaks_a_rule_between_fields_is_an_error() {
    let (mut app, entities) = scene_app(&[json!({
        "effect": EFFECT,
        "emitters": { "sparks": { "loop": true } }
    })]);
    app.step_frames(1, STEP);
    let message = format!(
        "entity {}: particles.emitters.sparks.loop: needs a duration.",
        entities[0].to_u64()
    );
    let state = app
        .world
        .get_component::<ParticlesState>(entities[0])
        .unwrap();
    assert_eq!(state.error.as_deref(), Some(message.as_str()));
    assert!(!emitter(&app, entities[0]).desc().looping);
}
