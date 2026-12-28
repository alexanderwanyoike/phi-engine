//! A project needs `ragdoll = true` in `[plugins]` for a model with rig parts (ADR 0025).

#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Name};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";

fn rigged_model() -> Value {
    json!({
        "name": "Body",
        "model": MODEL,
        "physics_rig": {
            "layers": ["parts"],
            "mask": [],
            "parts": [{ "bone": "Root", "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 }]
        }
    })
}

fn build(settings: &str, entities: Value) -> Result<App, String> {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_rig_project/scripts/index.ts");
    let prefab =
        json!({ "version": 24, "root": { "name": "Enemy", "children": [rigged_model()] } });
    let scene = json!({ "version": 24, "entities": entities });
    let reader = MemoryReader::default();
    let (root, bytes) = clip_only::clip_only();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Rig'\n[physics]\nlayers = ['parts']\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::from([("prefabs/rig.pfb".to_owned(), prefab.to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .map_err(|error| error.to_string())?
    .build_app_with_assets(true, AssetServer::new(reader))
    .map_err(|error| error.to_string())
}

fn spawner() -> Value {
    json!([{ "name": "Spawner", "scripts": [{ "component": "RigSpawner", "props": {} }] }])
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

#[test]
fn a_scene_with_rig_parts_does_not_load_without_the_ragdoll_plugin() {
    let error = build("", json!([rigged_model()]))
        .err()
        .expect("the load fails");
    assert_eq!(
        error,
        "failed to load entry scene: invalid scene physics in scenes/main.scn: \
         entities[0].physics_rig: ragdolls are off. Set ragdoll = true in [plugins] of phi.toml."
    );
    build("[plugins]\nragdoll = true\n", json!([rigged_model()])).unwrap();
}

#[test]
fn a_script_spawns_a_prefab_with_a_rig_only_with_the_ragdoll_plugin() {
    let mut app = build("[plugins]\nragdoll = true\n", spawner()).unwrap();
    app.step_frames(10, 1.0 / 60.0);
    assert_eq!(script_error(&app), None);
    assert!(app
        .world
        .query::<Name>()
        .into_iter()
        .any(|(_, name)| name.0 == "Body"));

    let mut app = build("", spawner()).unwrap();
    app.step_frames(10, 1.0 / 60.0);
    let error = script_error(&app).expect("the spawn fails");
    assert!(error.contains("physics_rig: ragdolls are off."), "{error}");
}
