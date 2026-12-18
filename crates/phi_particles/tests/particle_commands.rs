//! Tests that the particles commands change a live effect.

mod common;

use std::time::Duration;

use common::{ParticleApp, STEP};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_particles::{ParticleWorld, ParticlesPlugin};
use phi_scene::{
    apply_scene_command, EffectPath, ParticleEffect, Particles, SceneCommand, ScenePlugin,
    SetParticleEmitterArgs, SetParticlesArgs,
};
use serde_json::{json, Value};

const SMOKE: &str = "assets/effects/smoke.vfx";

fn sparks() -> Value {
    json!({ "name": "sparks", "lifetime": 10, "rate": 64 })
}

fn run(test: &mut ParticleApp, command: SceneCommand) {
    apply_scene_command(&mut test.app.world, command).unwrap();
}

fn set_seed(test: &mut ParticleApp, seed: u32) {
    let id = test.entity.to_u64();
    run(
        test,
        SceneCommand::SetParticles(SetParticlesArgs {
            id,
            seed: Some(seed),
            ..SetParticlesArgs::default()
        }),
    );
}

#[test]
fn a_new_emitter_value_changes_the_live_emitter_and_keeps_its_particles() {
    let mut test = ParticleApp::new(sparks());
    test.step(4, STEP);
    assert_eq!(test.emitter(0).store().len(), 4);
    let id = test.entity.to_u64();
    run(
        &mut test,
        SceneCommand::SetParticleEmitter(Box::new(SetParticleEmitterArgs {
            id,
            emitter: "sparks".to_owned(),
            set: Some(serde_json::from_value(json!({ "rate": 128 })).unwrap()),
            reset: false,
        })),
    );
    test.step(1, STEP);
    assert_eq!(test.emitter(0).desc().rate, 128.0);
    assert_eq!(test.emitter(0).store().len(), 6);
}

#[test]
fn a_new_seed_starts_the_effect_again() {
    let mut test = ParticleApp::new(sparks());
    test.step(4, STEP);
    set_seed(&mut test, 7);
    test.step(1, STEP);
    assert_eq!(test.emitter(0).store().len(), 5, "the same seed goes on");
    set_seed(&mut test, 9);
    test.step(1, STEP);
    assert_eq!(test.emitter(0).store().len(), 1);
}

#[test]
fn a_new_effect_starts_the_effect_again() {
    let reader = MemoryReader::default();
    let file = |emitter: Value| json!({ "emitters": [emitter] }).to_string().into_bytes();
    reader.insert(common::EFFECT, file(sparks())).unwrap();
    let smoke = json!({ "name": "puffs", "lifetime": 10, "rate": 128 });
    reader.insert(SMOKE, file(smoke)).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin)
        .add_plugin(ParticlesPlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths = [
        AssetPath::new(common::EFFECT).unwrap(),
        AssetPath::new(SMOKE).unwrap(),
    ];
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    let effect = server.load::<ParticleEffect>(common::EFFECT).unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Particles::new(effect));
    app.step_frames(4, STEP);
    apply_scene_command(
        &mut app.world,
        SceneCommand::SetParticles(SetParticlesArgs {
            id: entity.to_u64(),
            effect: Some(EffectPath::new(SMOKE).unwrap()),
            ..SetParticlesArgs::default()
        }),
    )
    .unwrap();
    app.step_frames(1, STEP);
    let instance = app
        .world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(entity)
        .unwrap();
    let emitter = &instance.emitters()[0];
    assert_eq!(emitter.desc().name, "puffs");
    assert_eq!(emitter.store().len(), 2);
}
