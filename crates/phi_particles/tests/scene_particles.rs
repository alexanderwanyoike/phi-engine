//! Tests that an entity of a scene plays its effect with the values of its `particles` field.

mod common;

use common::{effect_app, EFFECT, STEP};
use phi_core::{App, Entity};
use phi_particles::{EmitterState, ParticleWorld};
use phi_scene::{load_scene_into_world, SceneDocument};
use serde_json::{json, Value};

fn sparks() -> Value {
    json!({ "name": "sparks", "lifetime": 10, "rate": 64 })
}

/// Loads a scene with one entity for each `particles` value.
fn scene_app(particles: &[Value]) -> (App, Vec<Entity>) {
    let mut app = effect_app(&[sparks()]);
    let entities: Vec<Value> = particles
        .iter()
        .map(|particles| json!({ "particles": particles }))
        .collect();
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
