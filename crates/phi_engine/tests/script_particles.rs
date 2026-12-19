//! Scripts control the particles of an entity with `phi-engine/particles`. The scripts are in
//! `tests/fixtures/script_particles/scripts`, and the effect files are in memory.

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Color, Entity, Name};
use phi_engine::LoadedProject;
use phi_particles::ParticleWorld;
#[cfg(feature = "live_tools")]
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{EmitterPatch, ParticleEffect, Particles, ParticlesState};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

/// A step of 1/64 s, so that the rates give whole particles.
const DT: f32 = 1.0 / 64.0;

const RIFT_SPARKS: &str = "assets/effects/rift-sparks.vfx";

const WRAITH_INK: &str = "assets/effects/wraith-ink.vfx";

const HIT_BURST: &str = "assets/effects/hit-burst.vfx";

const INK_IMAGE: &str = "assets/images/ink.png";

fn rift_sparks() -> Value {
    json!({ "emitters": [{
        "name": "sparks", "lifetime": 0.5, "rate": 640,
        "speed": [0.5, 1], "spread_degrees": 30,
    }] })
}

fn wraith_ink() -> Value {
    json!({ "emitters": [
        {
            "name": "plume", "lifetime": 0.5, "rate": 640,
            "speed": [0.5, 1], "spread_degrees": 30,
        },
        { "name": "trail", "lifetime": 0.5, "rate": 640, "emitting": false },
    ] })
}

fn hit_burst() -> Value {
    json!({ "emitters": [{ "name": "shards", "lifetime": 1 }] })
}

fn ink_image() -> Vec<u8> {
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
fn start(entities: &[(&str, &str, &[&str])]) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_particles/scripts/index.ts");
    let entities: Vec<Value> = entities
        .iter()
        .map(|(name, effect, components)| {
            let scripts: Vec<Value> = components
                .iter()
                .map(|component| json!({ "component": component, "props": {} }))
                .collect();
            json!({
                "name": name,
                "transform3d": {
                    "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1],
                },
                "particles": { "effect": effect },
                "scripts": scripts,
            })
        })
        .collect();
    let scene = json!({ "version": 21, "entities": entities });
    let reader = MemoryReader::default();
    for (path, effect) in [
        (RIFT_SPARKS, rift_sparks()),
        (WRAITH_INK, wraith_ink()),
        (HIT_BURST, hit_burst()),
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

fn named(app: &App, name: &str) -> Entity {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap();
    entity
}

fn particles<'a>(app: &'a App, name: &str) -> &'a Particles {
    app.world
        .get_component::<Particles>(named(app, name))
        .unwrap()
}

/// The live particle count of each emitter after the last step.
fn counts(app: &App, name: &str) -> Vec<u32> {
    let state = app
        .world
        .get_component::<ParticlesState>(named(app, name))
        .unwrap();
    state.emitters.iter().map(|emitter| emitter.count).collect()
}

fn patch(value: Value) -> EmitterPatch {
    serde_json::from_value(value).unwrap()
}

/// The names of the entities that the scripts spawned, in spawn order, as JSON.
fn reports(app: &App) -> Vec<Value> {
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

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

#[test]
fn script_stops_and_plays_rift_sparks() {
    let mut app = start(&[("Gate", RIFT_SPARKS, &["RiftGate", "GateSwitch"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert!(!particles(&app, "Gate").playing, "the gate closes");
    assert_eq!(
        counts(&app, "Gate"),
        vec![0],
        "a closed gate spawns no sparks"
    );
    app.step_frames(1, DT);
    assert!(particles(&app, "Gate").playing, "the gate opens");
    assert_eq!(
        counts(&app, "Gate"),
        vec![10],
        "an open gate spawns 10 sparks in a step"
    );
    app.step_frames(1, DT);
    assert_eq!(
        counts(&app, "Gate"),
        vec![10],
        "the live sparks stay after a close"
    );
    app.step_frames(1, DT);
    assert_eq!(counts(&app, "Gate"), vec![20]);
    assert_eq!(script_error(&app), None);
}

#[test]
fn particles_getters_read_the_state_from_the_start_of_the_phase() {
    let mut app = start(&[("Gate", RIFT_SPARKS, &["SparkProbe"])]);
    app.step_frames(3, DT);
    assert_eq!(script_error(&app), None);
    let state = |playing: bool, count: u32| {
        json!({
            "effect": RIFT_SPARKS, "playing": playing, "finished": false,
            "tint": [1, 1, 1, 1], "name": "sparks", "emitting": true, "count": count,
        })
    };
    assert_eq!(
        reports(&app),
        vec![
            json!({ "update": 1, "before": state(true, 0), "after": state(true, 0) }),
            json!({ "update": 2, "before": state(true, 10), "after": state(true, 10) }),
            json!({ "update": 3, "before": state(false, 10), "after": state(false, 10) }),
        ]
    );
}

#[test]
fn the_wraith_compresses_its_plume_and_trails_ink() {
    let mut app = start(&[("Wraith", WRAITH_INK, &["WraithDash"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    let emitters = &particles(&app, "Wraith").emitters;
    let compressed = patch(json!({ "spread_degrees": 6, "speed": [0.1, 0.2] }));
    assert_eq!(emitters.get("plume"), Some(&compressed));
    assert_eq!(
        emitters.get("trail"),
        Some(&patch(json!({ "emitting": true })))
    );
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(particles(&app, "Wraith").emitters.get("plume"), None);
    let wraith = named(&app, "Wraith");
    let instance = app
        .world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(wraith)
        .unwrap();
    assert_eq!(instance.emitters()[0].desc().spread_degrees, 30.0);
    assert_eq!(counts(&app, "Wraith"), vec![20, 20]);
}

#[test]
fn a_script_bursts_tints_and_clears_an_effect() {
    let mut app = start(&[("Hit", HIT_BURST, &["HitFlash"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(counts(&app, "Hit"), vec![5]);
    assert_eq!(
        particles(&app, "Hit").tint,
        Color::rgba(1.0, 0.5, 0.25, 1.0)
    );
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(counts(&app, "Hit"), vec![0]);
}

#[test]
fn wrong_particles_calls_throw_at_the_call() {
    let mut app = start(&[("Wraith", WRAITH_INK, &["CallErrors"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert!(particles(&app, "Wraith").emitters.is_empty());
}

#[cfg(feature = "live_tools")]
#[test]
fn a_script_and_an_agent_make_the_same_particles_changes() {
    let mut scripted = start(&[("Wraith", WRAITH_INK, &["InkTwin"])]);
    scripted.step_frames(2, DT);
    assert_eq!(script_error(&scripted), None);

    let mut driven = start(&[("Wraith", WRAITH_INK, &[])]);
    let id = named(&driven, "Wraith").to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(folder.path()));
    let calls = [
        (
            "particles.set",
            json!({ "id": id, "tint": [1, 0.5, 0.25, 1] }),
        ),
        (
            "particles.set_emitter",
            json!({ "id": id, "emitter": "plume", "set": every_field() }),
        ),
        (
            "particles.set_emitter",
            json!({ "id": id, "emitter": "trail", "set": { "emitting": true } }),
        ),
        (
            "particles.burst",
            json!({ "id": id, "emitter": "trail", "count": 3 }),
        ),
    ];
    for (method, params) in calls {
        rpc.dispatch(&mut driven, method, params)
            .unwrap_or_else(|error| panic!("{method}: {error}"));
    }
    driven.step_frames(2, DT);
    assert_eq!(script_error(&driven), None);

    // The handle of the linked image is not in the file form, so the test compares that form.
    let plume = serde_json::to_value(&particles(&scripted, "Wraith").emitters["plume"]).unwrap();
    assert_eq!(plume, serde_json::to_value(patch(every_field())).unwrap());
    assert_eq!(particles(&scripted, "Wraith"), particles(&driven, "Wraith"));
    assert_eq!(counts(&scripted, "Wraith"), counts(&driven, "Wraith"));
    assert!(counts(&driven, "Wraith").iter().all(|count| *count > 0));
}

/// The values of the InkTwin script, in the form of an effect file.
#[cfg(feature = "live_tools")]
fn every_field() -> Value {
    json!({
        "max": 512, "rate": 30, "rate_per_unit": 2, "bursts": [{ "time": 0, "count": 4 }],
        "duration": 2, "loop": true, "prewarm": 0, "lifetime": [0.4, 0.6],
        "emission_shape": { "kind": "ring", "radius": 0.5, "thickness": 0.1 },
        "axis": [0, 0, 1], "direction": [0, 1, 0], "spread_degrees": 20, "speed": 1,
        "inherit_velocity": 0.5, "gravity": [0, -2, 0], "drag": 0.25,
        "radial_acceleration": 1, "tangential_acceleration": -1,
        "size": { "start": [0.1, 0.2], "curve": [[0, 1], [1, 0]] },
        "rotation_degrees": [0, 360], "spin_degrees": 90,
        "color": [[0, [2, 1, 0.5, 1]], [1, [0, 0, 0, 0]]], "alpha": [[0, 1], [1, 0]],
        "emissive": 2, "draw": { "kind": "velocity", "stretch": 0.5 }, "image": INK_IMAGE,
        "filter": "pixelated",
        "flipbook": {
            "columns": 2, "rows": 2, "frames": 3, "fps": 12, "start_frame": 1,
            "random_start": true,
        },
        "blend": "alpha", "space": "world", "soft_distance": 0.25,
    })
}

#[test]
fn get_names_an_effect_with_no_file_path() {
    let mut app = start(&[("Gate", RIFT_SPARKS, &["SparkProbe"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    // The asset server gives a path to each handle that it made. Handles of a second server
    // have the ids 0, 1, 2 and so on, so the first id past the paths of the game has no path.
    let game = app.world.get_resource::<AssetServer>().unwrap();
    let mut other = AssetServer::new(MemoryReader::default());
    let handle = (0..)
        .map(|index| {
            other
                .load::<ParticleEffect>(&format!("assets/effects/{index}.vfx"))
                .unwrap()
        })
        .find(|handle| game.path(*handle).is_none())
        .unwrap();
    let gate = named(&app, "Gate");
    app.world
        .get_component_mut::<Particles>(gate)
        .unwrap()
        .effect = handle;
    app.step_frames(1, DT);
    let game = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(game.path(handle), None, "the step loaded no new asset");
    let error = script_error(&app).unwrap_or_default();
    let expected = "get(Particles.of('assets/effects/rift-sparks.vfx')) found Particles whose \
                    effect has no file path.";
    assert!(error.contains(expected), "{error}");
}
