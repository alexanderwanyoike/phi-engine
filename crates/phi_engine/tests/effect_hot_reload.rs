//! A saved effect file, or an image of the effect, changes the running desktop game.

#![cfg(all(not(target_arch = "wasm32"), feature = "live_tools"))]

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_asset::{AssetServer, Handle};
use phi_core::{App, Entity};
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_particles::{EmitterState, ParticleWorld};
use phi_scene::{ParticleEffect, Particles};
use serde_json::{json, Value};

const FRAME: f32 = 1.0 / 60.0;
const EFFECT: &str = "assets/effects/sparks.vfx";

fn sparks(rate: Value) -> Value {
    json!({ "emitters": [{ "name": "sparks", "lifetime": 10, "rate": rate }] })
}

/// A project whose scene has one entity that plays `effect`.
fn project(effect: &Value) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    fs::create_dir_all(path.join("scenes")).unwrap();
    fs::create_dir_all(path.join("assets/effects")).unwrap();
    fs::write(
        path.join(MANIFEST_FILE),
        "[project]\nname = \"Effect reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"scripts/index.js\"\n",
    )
    .unwrap();
    let scene = json!({
        "version": 21,
        "entities": [{ "name": "Sparks", "particles": { "effect": EFFECT, "seed": 3 } }]
    });
    fs::write(path.join("scenes/main.scn"), scene.to_string()).unwrap();
    fs::write(path.join(EFFECT), effect.to_string()).unwrap();
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    app.step_frames(1, FRAME);
    app
}

/// Steps frames until `ready`. The file watch sends its events from another thread, so the
/// test steps the game until the reload is there, for 5 seconds at most.
fn wait_for(app: &mut App, description: &str, mut ready: impl FnMut(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(app) {
        assert!(Instant::now() < deadline, "{description}");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn save(file: &Path, effect: &Value) {
    let temporary = file.with_extension("new");
    fs::write(&temporary, effect.to_string()).unwrap();
    fs::rename(temporary, file).unwrap();
}

fn sparks_entity(app: &App) -> (Entity, Handle<ParticleEffect>) {
    let (entity, particles) = app.world.query::<Particles>().into_iter().next().unwrap();
    (entity, particles.effect)
}

fn version(app: &App, effect: Handle<ParticleEffect>) -> Option<u32> {
    app.world
        .get_resource::<AssetServer>()
        .unwrap()
        .assets::<ParticleEffect>()
        .version(effect)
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
fn a_saved_effect_file_changes_the_live_emitters_and_keeps_their_particles() {
    let project = project(&sparks(json!(60)));
    let mut app = start(project.path());
    let (entity, effect) = sparks_entity(&app);
    wait_for(&mut app, "the effect did not load", |app| {
        version(app, effect).is_some()
    });
    app.step_frames(30, FRAME);
    let before = emitter(&app, entity).store().len();
    assert!(before > 20, "{before}");
    let loaded = version(&app, effect);

    save(&project.path().join(EFFECT), &sparks(json!(120)));
    wait_for(&mut app, "the saved effect did not reload", |app| {
        version(app, effect) > loaded
    });
    app.step_frames(1, FRAME);

    let emitter = emitter(&app, entity);
    assert_eq!(emitter.desc().rate, 120.0);
    assert!(emitter.store().len() > before, "{}", emitter.store().len());
}
