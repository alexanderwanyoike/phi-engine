//! Scripts change the sky with `Environment.set({ sky })`, and `engine.state` gives the new sky.

#![cfg(feature = "live_tools")]

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::App;
use phi_engine::LoadedProject;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;
const STORM_SKY: &str = "assets/materials/storm-sky.mat";
const SKY_SHADER: &str = "assets/shaders/storm-sky.wesl";

/// The game with one entity that has the script `component`.
fn start(component: &str) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_sky/scripts/index.ts");
    let scene = json!({
        "version": 21,
        "entities": [{
            "name": "Rift",
            "transform3d": {
                "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1],
            },
            "scripts": [{ "component": component, "props": {} }],
        }],
    });
    let reader = MemoryReader::default();
    let material = json!({ "kind": "sky", "shader": SKY_SHADER });
    reader
        .insert(STORM_SKY, material.to_string().into_bytes())
        .unwrap();
    LoadedProject::from_sources(
        "[project]\nname = 'Script sky'\n[render_textures.rift-view]\nsize = [64, 64]\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

fn environment(app: &mut App) -> Value {
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(folder.path()));
    let mut state = rpc.dispatch(app, "engine.state", json!({})).unwrap();
    state["environment"].take()
}

#[test]
fn a_script_changes_the_sky_and_engine_state_gives_the_new_sky() {
    let mut app = start("RiftSky");
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    let state = environment(&mut app);
    assert_eq!(
        state["sky"],
        json!({
            "material": STORM_SKY,
            "params": {
                "flashRate": 0.4,
                "drift": [1.0, 0.5],
                "planetDirection": [0.0, 1.0, 0.0],
                "tint": [1.0, 0.5, 0.25, 1.0],
                "stars": "assets/images/stars.png",
                "view": { "render_texture": "rift-view" },
            },
        })
    );
    assert_eq!(state["sky_light_intensity"], json!(0.6_f32));

    app.step_frames(2, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(environment(&mut app)["sky"], json!("gradient"));
}

#[test]
fn a_bad_sky_throws_at_the_call_and_changes_nothing() {
    let mut app = start("SkyErrors");
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    let state = environment(&mut app);
    assert_eq!(state["sky"], json!("gradient"));
    assert_eq!(state["sky_light_intensity"], json!(0.0));
}
