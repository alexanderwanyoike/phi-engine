//! Scripts control the particles of an entity with `phi-engine/particles`. The scripts are in
//! `tests/fixtures/script_particles/scripts`, and the effect files are in memory.

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Name};
use phi_engine::LoadedProject;
use phi_scene::Particles;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

/// A step of 1/64 s, so that the rates give whole particles.
const DT: f32 = 1.0 / 64.0;

const RIFT_SPARKS: &str = "assets/effects/rift-sparks.vfx";

fn rift_sparks() -> Value {
    json!({ "emitters": [{
        "name": "sparks", "lifetime": 0.5, "rate": 640,
        "speed": [0.5, 1], "spread_degrees": 30,
    }] })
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
    for (path, effect) in [(RIFT_SPARKS, rift_sparks())] {
        reader
            .insert(path, effect.to_string().into_bytes())
            .unwrap();
    }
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

fn particles<'a>(app: &'a App, name: &str) -> &'a Particles {
    let (entity, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap();
    app.world.get_component::<Particles>(entity).unwrap()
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
    app.step_frames(1, DT);
    assert!(particles(&app, "Gate").playing, "the gate opens");
}
