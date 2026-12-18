//! Tests that scenes and prefabs keep the `particles` field of an entity.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{export_scene, load_scene_into_world, SceneDocument, ScenePlugin};
use serde_json::{json, Value};

const SPARKS: &str = "assets/effects/rift-sparks.vfx";

fn app() -> App {
    let reader = MemoryReader::default();
    let effect = json!({ "emitters": [{ "name": "sparks", "lifetime": 1 }] });
    reader
        .insert(SPARKS, effect.to_string().into_bytes())
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths = [AssetPath::new(SPARKS).unwrap()];
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

/// Loads `scene` and gives the exported scene, or the first error as text.
fn export_after_load(scene: Value) -> Result<Value, String> {
    let document: SceneDocument = serde_json::from_value(scene).map_err(|e| e.to_string())?;
    let mut app = app();
    load_scene_into_world(&mut app.world, &document).map_err(|e| e.to_string())?;
    let exported = export_scene(&app.world).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(exported).unwrap())
}

#[test]
fn scene_particles_field_round_trips_through_export() {
    let particles = json!({
        "effect": SPARKS,
        "playing": false,
        "seed": 7,
        "tint": [1.0, 0.5, 0.25, 1.0],
        "despawn_when_done": true,
        "emitters": { "sparks": { "rate": 64.0 } }
    });
    let exported = export_after_load(json!({
        "version": 21,
        "entities": [{ "name": "portal", "particles": particles }]
    }));
    assert_eq!(
        exported.map(|scene| (
            scene["version"].clone(),
            scene["entities"][0]["particles"].clone()
        )),
        Ok((json!(21), particles))
    );
}
