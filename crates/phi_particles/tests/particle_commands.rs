//! Tests that the particles commands change a live effect.

mod common;

use std::time::Duration;

use common::{ParticleApp, STEP};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Quat, Transform2D, Transform3D};
use phi_particles::{ParticleWorld, ParticlesPlugin};
use phi_scene::{
    apply_scene_command, EffectPath, ParticleDraws, ParticleEffect, Particles, ParticlesState,
    SceneCommand, ScenePlugin, SetParticleEmitterArgs, SetParticlesArgs,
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

#[test]
fn new_values_after_a_reload_with_other_emitters_start_the_effect_again() {
    let reader = MemoryReader::default();
    let first = json!({ "name": "first", "lifetime": 10, "rate": 64 });
    let second = json!({ "name": "second", "lifetime": 10, "rate": 0 });
    let file = |emitters: Value| json!({ "emitters": emitters }).to_string().into_bytes();
    reader
        .insert(common::EFFECT, file(json!([first, second])))
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(ScenePlugin)
        .add_plugin(ParticlesPlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(common::EFFECT).unwrap();
    server.hold([path.clone()]);
    server.complete_held().unwrap();
    let effect = server.load::<ParticleEffect>(common::EFFECT).unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Particles::new(effect));
    app.step_frames(4, STEP);
    reader
        .insert(common::EFFECT, file(json!([second, first])))
        .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.complete_held().unwrap();
    apply_scene_command(
        &mut app.world,
        SceneCommand::SetParticleEmitter(Box::new(SetParticleEmitterArgs {
            id: entity.to_u64(),
            emitter: "first".to_owned(),
            set: Some(serde_json::from_value(json!({ "rate": 128 })).unwrap()),
            reset: false,
        })),
    )
    .unwrap();
    app.step_frames(1, STEP);
    let emitters = app
        .world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(entity)
        .unwrap()
        .emitters();
    let counts: Vec<(&str, usize)> = emitters
        .iter()
        .map(|emitter| (emitter.desc().name.as_str(), emitter.store().len()))
        .collect();
    assert_eq!(counts, vec![("second", 0), ("first", 2)]);
}

#[test]
fn a_play_starts_a_finished_effect_again() {
    let mut test = ParticleApp::new(json!({
        "name": "hit", "lifetime": 0.125, "duration": 0.125,
        "bursts": [{ "time": 0, "count": 4 }],
    }));
    test.step(16, STEP);
    let state = test.app.world.get_component::<ParticlesState>(test.entity);
    assert!(state.is_some_and(|state| state.finished));
    let id = test.entity.to_u64();
    run(
        &mut test,
        SceneCommand::SetParticles(SetParticlesArgs {
            id,
            playing: Some(true),
            ..SetParticlesArgs::default()
        }),
    );
    test.step(1, STEP);
    assert_eq!(test.emitter(0).store().len(), 4);
}

fn set_space(test: &mut ParticleApp, space: &str) {
    let id = test.entity.to_u64();
    run(
        test,
        SceneCommand::SetParticleEmitter(Box::new(SetParticleEmitterArgs {
            id,
            emitter: "sparks".to_owned(),
            set: Some(serde_json::from_value(json!({ "space": space })).unwrap()),
            reset: false,
        })),
    );
}

/// The drawn position, size, stretch axis and rotation of each particle.
fn drawn(test: &ParticleApp) -> Vec<[f32; 8]> {
    let draws = test.app.world.get_resource::<ParticleDraws>().unwrap();
    draws
        .instances
        .iter()
        .map(|instance| {
            let [x, y, z, size] = instance.position_size;
            let [ax, ay, az, rotation] = instance.axis_rotation;
            [x, y, z, size, ax, ay, az, rotation]
        })
        .collect()
}

fn assert_same_draws(left: &[[f32; 8]], right: &[[f32; 8]]) {
    assert_eq!(left.len(), right.len());
    for (left, right) in left.iter().zip(right) {
        let near = left
            .iter()
            .zip(right)
            .all(|(left, right)| (left - right).abs() < 1e-4);
        assert!(near, "{left:?} is not drawn at {right:?}");
    }
}

/// Eight moving particles with sizes and rotations in a sphere around the emitter. The velocity
/// draw shows the velocity of each particle in its stretch axis.
fn moving_sparks(space: &str) -> ParticleApp {
    ParticleApp::new(json!({
        "name": "sparks", "lifetime": 10, "space": space,
        "bursts": [{ "time": 0, "count": 8 }],
        "emission_shape": { "kind": "sphere", "radius": 1 },
        "speed": [1, 2], "spread_degrees": 90,
        "draw": { "kind": "velocity", "stretch": 0.5 },
        "size": [0.1, 0.3], "rotation_degrees": [0, 90],
    }))
}

#[test]
fn a_new_space_keeps_the_live_3d_particles_where_they_are_drawn() {
    let mut test = moving_sparks("local");
    let transform = Transform3D::from_xyz(3.0, 1.0, -2.0)
        .with_rotation(Quat::from_rotation_y(0.7))
        .with_uniform_scale(2.0);
    test.app.world.insert_component(test.entity, transform);
    test.step(1, STEP);
    let before = drawn(&test);
    assert_eq!(before.len(), 8);
    assert!(before
        .iter()
        .all(|draw| draw[4..7].iter().any(|axis| *axis != 0.0)));
    set_space(&mut test, "world");
    test.step(1, 0.0);
    assert_same_draws(&drawn(&test), &before);
}

#[test]
fn a_new_space_keeps_the_live_2d_particles_where_they_are_drawn() {
    let mut test = moving_sparks("world");
    let transform = Transform2D::from_xy(3.0, 4.0)
        .with_rotation(0.5)
        .with_scale(2.0, 2.0);
    test.app.world.insert_component(test.entity, transform);
    test.step(1, STEP);
    let before = drawn(&test);
    assert_eq!(before.len(), 8);
    assert!(before
        .iter()
        .all(|draw| draw[4..7].iter().any(|axis| *axis != 0.0)));
    set_space(&mut test, "local");
    test.step(1, 0.0);
    assert_same_draws(&drawn(&test), &before);
    // A local particle starts in the unit sphere and moves at most 2 units each second.
    let reach = 1.0 + 2.0 * STEP + 1e-5;
    assert!(test.emitter(0).store().positions()[0].length() <= reach);
}
