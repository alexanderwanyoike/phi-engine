//! An app with one effect entity, for the particle tests.

#![allow(
    dead_code,
    reason = "each test file compiles this module, and only some of them use each item"
)]

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Entity};
use phi_particles::{EmitterState, ParticleWorld, ParticlesPlugin};
use phi_scene::{ParticleEffect, Particles, ScenePlugin};
use serde_json::{json, Value};

pub const EFFECT: &str = "assets/effects/test.vfx";

/// A step of 1/64 s, so that `rate * dt` and the ages are exact in f32.
pub const STEP: f32 = 1.0 / 64.0;

pub struct ParticleApp {
    pub app: App,
    pub entity: Entity,
}

impl ParticleApp {
    /// An app with one entity that plays an effect with the given emitter.
    pub fn new(emitter: Value) -> Self {
        Self::with_emitters(&[emitter], Some(7))
    }

    pub fn with_emitters(emitters: &[Value], seed: Option<u32>) -> Self {
        let mut app = effect_app(emitters);
        let effect = app
            .world
            .get_resource_mut::<AssetServer>()
            .unwrap()
            .load::<ParticleEffect>(EFFECT)
            .unwrap();
        let entity = app.world.spawn();
        let mut particles = Particles::new(effect);
        particles.seed = seed;
        app.world.insert_component(entity, particles);
        Self { app, entity }
    }

    pub fn step(&mut self, frames: u32, dt: f32) {
        self.app.step_frames(frames, dt);
    }

    pub fn emitter(&self, index: usize) -> &EmitterState {
        &self
            .app
            .world
            .get_resource::<ParticleWorld>()
            .unwrap()
            .instance(self.entity)
            .expect("the entity has an effect instance")
            .emitters()[index]
    }
}

/// An app with the particle plugins and the loaded effect file `EFFECT` with the given
/// emitters, and no entity.
pub fn effect_app(emitters: &[Value]) -> App {
    let reader = MemoryReader::default();
    reader
        .insert(
            EFFECT,
            json!({ "emitters": emitters }).to_string().into_bytes(),
        )
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin)
        .add_plugin(ParticlesPlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths = [AssetPath::new(EFFECT).unwrap()];
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

/// `base` with `fields` in place of its fields of the same name.
pub fn merged(mut base: Value, fields: Value) -> Value {
    let Value::Object(fields) = fields else {
        panic!("the fields are not an object: {fields}");
    };
    base.as_object_mut()
        .expect("the base is an object")
        .extend(fields);
    base
}
