//! Tests the particles data and commands between Rust and the scripts. Each script is plain
//! JavaScript that reports what it got as the names of the entities that it spawns.

use std::path::Path;
use std::time::Duration;

use phi_asset::{AssetPath, AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Entity, Name};
use phi_scene::{
    apply_scene_command, EmitterStatus, ParticleEffect, Particles, ParticlesState, SceneCommand,
    ScenePlugin, SetParticlesArgs,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const SPARKS: &str = "assets/effects/rift-sparks.vfx";

/// Keeps the script id of the gate, and runs `body` only in the update phase.
const GATE_STEP: &str = r"
let gate = null;
let step = 0;
globalThis.__phiStep = (json) => {
  const payload = JSON.parse(json);
  gate ??= payload.new_entities.find((entity) => entity.name === 'gate')?.id ?? null;
  if (payload.phase !== 'update') return '[]';
  step += 1;
  return JSON.stringify(commands(payload));
};
";

/// An app with the entity `gate`, which plays the loaded effect `SPARKS`, and the script.
fn start(test: &str, script: &str) -> (App, Entity) {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    std::fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    let script = format!("globalThis.__phiProtocolVersion = 37;\n{script}");
    std::fs::write(&entry, script).unwrap();
    let reader = MemoryReader::default();
    let sparks = json!({ "emitters": [{ "name": "sparks", "lifetime": 1, "rate": 8 }] });
    reader
        .insert(SPARKS, sparks.to_string().into_bytes())
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(SPARKS).unwrap();
    server.hold([path.clone()]);
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    let effect = server.load::<ParticleEffect>(SPARKS).unwrap();
    let gate = app.world.spawn();
    app.world.insert_component(gate, Name("gate".to_owned()));
    app.world.insert_component(gate, Particles::new(effect));
    (app, gate)
}

/// The names of the entities that the script spawned, in spawn order, as JSON.
fn reports(app: &App) -> Vec<Value> {
    let mut found: Vec<(u64, Value)> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| name.0 != "gate")
        .map(|(entity, name)| (entity.to_u64(), serde_json::from_str(&name.0).unwrap()))
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, report)| report).collect()
}

fn last_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.last_error().map(str::to_owned)
}

fn sparks_state(playing: bool, finished: bool, emitting: bool, count: u32) -> Value {
    json!({
        "effect": SPARKS, "playing": playing, "finished": finished, "tint": [1, 1, 1, 1],
        "emitters": [{ "name": "sparks", "emitting": emitting, "count": count }],
    })
}

#[test]
fn the_scripts_get_the_particles_of_a_new_entity() {
    let script = r"
let reported = false;
globalThis.__phiStep = (json) => {
  const payload = JSON.parse(json);
  const gate = payload.new_entities.find((entity) => entity.name === 'gate');
  if (reported || !gate) return '[]';
  reported = true;
  return JSON.stringify([{ op: 'spawn', local_id: -1, name: JSON.stringify(gate.particles ?? null) }]);
};";
    let (mut app, _) = start("particles_new_entity", script);
    app.tick(0.0);
    assert_eq!(last_error(&app), None);
    assert_eq!(reports(&app), vec![sparks_state(true, false, true, 0)]);
}

#[test]
fn the_scripts_get_the_particles_of_an_entity_only_when_they_change() {
    let script = format!(
        "{GATE_STEP}
const commands = (payload) => [{{
  op: 'spawn', local_id: -step,
  name: JSON.stringify(payload.particles_updates.map(({{ id, particles }}) =>
    ({{ gate: id === gate, particles }}))),
}}];"
    );
    let (mut app, gate) = start("particles_updates", &script);
    app.tick(0.0);
    apply_scene_command(
        &mut app.world,
        SceneCommand::SetParticles(SetParticlesArgs {
            id: gate.to_u64(),
            playing: Some(false),
            ..SetParticlesArgs::default()
        }),
    )
    .unwrap();
    app.tick(0.0);
    app.tick(0.0);
    app.world.insert_component(
        gate,
        ParticlesState {
            playing: false,
            finished: true,
            emitters: vec![EmitterStatus {
                name: "sparks".to_owned(),
                emitting: true,
                count: 3,
            }],
            error: None,
        },
    );
    app.tick(0.0);
    app.world.remove_component::<Particles>(gate);
    app.tick(0.0);
    assert_eq!(last_error(&app), None);
    let update = |particles: Value| json!([{ "gate": true, "particles": particles }]);
    assert_eq!(
        reports(&app),
        vec![
            json!([]),
            update(sparks_state(false, false, true, 0)),
            json!([]),
            update(sparks_state(false, true, true, 3)),
            update(Value::Null),
        ]
    );
}
