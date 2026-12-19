//! Tests that an entity of a scene plays its effect with the values of its `particles` field.

mod common;

use common::{effect_app, EFFECT, STEP};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Entity};
use phi_particles::{EmitterState, ParticleWorld, ParticlesPlugin};
use phi_scene::{
    apply_scene_command, load_scene_into_world, Particles, ParticlesState, SceneCommand,
    SceneDocument, ScenePlugin, SetParticlesArgs,
};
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
fn a_particles_reset_drops_an_unknown_emitter_patch_and_clears_the_error() {
    let (mut app, entities) = scene_app_with_entities(vec![json!({
        "particles": { "effect": EFFECT, "emitters": { "spark": { "rate": 8 } } }
    })]);
    app.step_frames(1, STEP);
    let id = entities[0].to_u64();
    let state = app
        .world
        .get_component::<ParticlesState>(entities[0])
        .unwrap();
    let error = state.error.as_deref().unwrap_or_default();
    assert!(error.contains("has no emitter \"spark\""), "{error}");
    let reset = serde_json::from_value::<SceneCommand>(
        json!({ "type": "set_particles", "id": id, "reset": true }),
    )
    .map_err(|error| error.to_string())
    .and_then(|command| {
        apply_scene_command(&mut app.world, command).map_err(|error| error.to_string())
    });
    assert_eq!(reset.err(), None);
    app.step_frames(1, STEP);
    let state = app
        .world
        .get_component::<ParticlesState>(entities[0])
        .unwrap();
    assert_eq!(state.error, None);
    let particles = app.world.get_component::<Particles>(entities[0]).unwrap();
    assert!(particles.emitters.is_empty(), "{:?}", particles.emitters);
}

#[test]
fn a_particles_reset_keeps_the_live_particles() {
    let (mut app, entities) = scene_app(&[json!({
        "effect": EFFECT,
        "seed": 7,
        "emitters": { "sparks": { "rate": 128 } }
    })]);
    app.step_frames(4, STEP);
    let before = emitter(&app, entities[0]).store().clone();
    assert_eq!(before.len(), 8);
    apply_scene_command(
        &mut app.world,
        SceneCommand::SetParticles(SetParticlesArgs {
            id: entities[0].to_u64(),
            reset: true,
            ..SetParticlesArgs::default()
        }),
    )
    .unwrap();
    app.step_frames(1, STEP);
    let emitter = emitter(&app, entities[0]);
    assert_eq!(emitter.desc().rate, 64.0);
    // A restart would empty the store and spawn again from the first seed.
    assert_eq!(emitter.store().len(), 9);
    assert_eq!(&emitter.store().seeds()[..8], before.seeds());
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

const LATE: &str = "assets/effects/late.vfx";

/// Loads a scene with an entity that plays `LATE` and then an entity that plays `EFFECT`, and
/// gives the particles of the second entity after 4 steps. `LATE` loads only when `late_loads`.
fn second_store(late_loads: bool) -> phi_particles::ParticleStore {
    let reader = MemoryReader::default();
    let file = json!({ "emitters": [sparks()] }).to_string().into_bytes();
    reader.insert(EFFECT, file.clone()).unwrap();
    let mut ready = vec![AssetPath::new(EFFECT).unwrap()];
    if late_loads {
        reader.insert(LATE, file).unwrap();
        ready.push(AssetPath::new(LATE).unwrap());
    }
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin)
        .add_plugin(ParticlesPlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold(ready.clone());
    server.wait_ready(&ready, Duration::from_secs(2)).unwrap();
    let document: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "entities": [
            { "particles": { "effect": LATE } },
            { "particles": { "effect": EFFECT } }
        ]
    }))
    .unwrap();
    let entities = load_scene_into_world(&mut app.world, &document).unwrap();
    app.step_frames(4, STEP);
    emitter(&app, entities[1]).store().clone()
}

#[test]
fn the_default_seed_does_not_depend_on_when_other_effects_load() {
    let with_late = second_store(true);
    assert_eq!(with_late.len(), 4);
    assert_eq!(with_late, second_store(false));
}
