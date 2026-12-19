//! The game of the script particles tests. The scripts are in
//! `tests/fixtures/script_particles/scripts`, and the effect files are in memory.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Entity, Name};
use phi_engine::LoadedProject;
use phi_particles::{ParticleStore, ParticleWorld};
use phi_scene::{EmitterPatch, Particles, ParticlesState};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

/// A step of 1/64 s, so that the rates give whole particles.
pub const DT: f32 = 1.0 / 64.0;

pub const RIFT_SPARKS: &str = "assets/effects/rift-sparks.vfx";

pub const WRAITH_INK: &str = "assets/effects/wraith-ink.vfx";

pub const HIT_BURST: &str = "assets/effects/hit-burst.vfx";

/// A one-shot burst of 24 shards that live for 0.25 s.
pub const HIT_SPARK: &str = "assets/effects/hit-spark.vfx";

/// A world space trail that spawns 8 particles for each unit that the entity moves.
pub const DASH_TRAIL: &str = "assets/effects/dash-trail.vfx";

/// Eight still particles at the emitter in local space, and the same in world space.
pub const DRIFT_LOCAL: &str = "assets/effects/drift-local.vfx";
pub const DRIFT_WORLD: &str = "assets/effects/drift-world.vfx";

pub const INK_IMAGE: &str = "assets/images/ink.png";

pub fn rift_sparks() -> Value {
    json!({ "emitters": [{
        "name": "sparks", "lifetime": 0.5, "rate": 640,
        "speed": [0.5, 1], "spread_degrees": 30,
    }] })
}

pub fn wraith_ink() -> Value {
    json!({ "emitters": [
        {
            "name": "plume", "lifetime": 0.5, "rate": 640,
            "speed": [0.5, 1], "spread_degrees": 30,
            "size": 0.1, "color": [0.7, 0.3, 1, 1],
        },
        { "name": "trail", "lifetime": 0.5, "rate": 640, "emitting": false },
    ] })
}

pub fn hit_burst() -> Value {
    json!({ "emitters": [{ "name": "shards", "lifetime": 1 }] })
}

pub fn hit_spark() -> Value {
    json!({ "emitters": [{
        "name": "shards", "lifetime": 0.25, "duration": 0.1,
        "bursts": [{ "time": 0, "count": 24 }], "speed": 2, "spread_degrees": 180,
        "size": 0.1, "color": [4, 1.6, 0.4, 1], "shape": "circle", "blend": "add",
    }] })
}

pub fn dash_trail() -> Value {
    json!({ "emitters": [{
        "name": "trail", "lifetime": 10, "rate_per_unit": 8, "emitting": false, "space": "world",
        "size": 0.08, "color": [0.3, 0.9, 1, 1], "shape": "circle",
    }] })
}

pub fn drift(space: &str) -> Value {
    json!({ "emitters": [{
        "name": "drift", "lifetime": 10, "bursts": [{ "time": 0, "count": 8 }], "space": space,
    }] })
}

pub fn ink_image() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(4, 4, image::Rgba([40, 20, 60, 255]))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

/// The game with one entity for each `(name, effect, components)`. Each entity plays its
/// effect.
pub fn start(entities: &[(&str, &str, &[&str])]) -> App {
    let entities = entities
        .iter()
        .map(|(name, effect, components)| {
            let mut entity = entity(name, components);
            entity["particles"] = json!({ "effect": effect });
            entity
        })
        .collect();
    start_scene(entities)
}

/// A scene entity at the origin with the script components.
pub fn entity(name: &str, components: &[&str]) -> Value {
    let scripts: Vec<Value> = components
        .iter()
        .map(|component| json!({ "component": component, "props": {} }))
        .collect();
    json!({
        "name": name,
        "transform3d": {
            "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1],
        },
        "scripts": scripts,
    })
}

/// The game with the scene entities.
pub fn start_scene(entities: Vec<Value>) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_particles/scripts/index.ts");
    let scene = json!({ "version": 21, "entities": entities });
    let reader = MemoryReader::default();
    for (path, effect) in [
        (RIFT_SPARKS, rift_sparks()),
        (WRAITH_INK, wraith_ink()),
        (HIT_BURST, hit_burst()),
        (HIT_SPARK, hit_spark()),
        (DASH_TRAIL, dash_trail()),
        (DRIFT_LOCAL, drift("local")),
        (DRIFT_WORLD, drift("world")),
    ] {
        reader
            .insert(path, effect.to_string().into_bytes())
            .unwrap();
    }
    reader.insert(INK_IMAGE, ink_image()).unwrap();
    LoadedProject::from_sources(
        "[project]\nname = 'Script particles'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

/// Waits until the asset server has loaded `path`. A script spawn starts the load of its
/// effect, and the load ends on another thread.
pub fn wait_for(app: &mut App, path: &str) {
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(path).unwrap();
    server.wait_ready(&[path], Duration::from_secs(5)).unwrap();
}

pub fn named(app: &App, name: &str) -> Entity {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap();
    entity
}

pub fn particles<'a>(app: &'a App, name: &str) -> &'a Particles {
    app.world
        .get_component::<Particles>(named(app, name))
        .unwrap()
}

/// The live particle count of each emitter after the last step.
pub fn counts(app: &App, name: &str) -> Vec<u32> {
    let state = app
        .world
        .get_component::<ParticlesState>(named(app, name))
        .unwrap();
    state.emitters.iter().map(|emitter| emitter.count).collect()
}

/// The live particles of the emitter at `index` of the entity.
pub fn store<'a>(app: &'a App, name: &str, index: usize) -> &'a ParticleStore {
    app.world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(named(app, name))
        .unwrap()
        .emitters()[index]
        .store()
}

pub fn patch(value: Value) -> EmitterPatch {
    serde_json::from_value(value).unwrap()
}

/// The names of the entities that the scripts spawned, in spawn order, as JSON.
pub fn reports(app: &App) -> Vec<Value> {
    let mut found: Vec<(u64, Value)> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter_map(|(entity, name)| {
            let report = serde_json::from_str(&name.0).ok()?;
            Some((entity.to_u64(), report))
        })
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, report)| report).collect()
}

pub fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}
