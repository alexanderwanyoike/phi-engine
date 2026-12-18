//! Tests the particle methods of the RPC.

use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::ScenePlugin;
use serde_json::{json, Value};

const SPARKS: &str = "assets/effects/sparks.vfx";

/// An app with the effect `SPARKS` in its asset store and one empty entity.
struct ParticleRpc {
    app: App,
    rpc: RpcDispatcher,
    entity: Entity,
}

impl ParticleRpc {
    fn new() -> Self {
        let reader = MemoryReader::default();
        let effect = json!({ "emitters": [
            { "name": "sparks", "lifetime": 1, "rate": 8 },
            { "name": "trail", "lifetime": 1, "rate": 4 }
        ] });
        reader
            .insert(SPARKS, effect.to_string().into_bytes())
            .unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(ScenePlugin);
        let entity = app.world.spawn();
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app,
            rpc: RpcDispatcher::new(64, 64, folder),
            entity,
        }
    }

    fn id(&self) -> u64 {
        self.entity.to_u64()
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.rpc.dispatch(&mut self.app, method, params)
    }
}

#[test]
fn particles_set_adds_the_component() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    let result = test.call(
        "particles.set",
        json!({ "id": id, "effect": SPARKS, "seed": 3, "despawn_when_done": true }),
    );
    assert_eq!(result, Ok(json!({ "kind": "updated", "id": id })));
    let export = test.call("scene.export", json!({})).unwrap();
    assert_eq!(
        export["entities"][0]["particles"],
        json!({ "effect": SPARKS, "seed": 3, "despawn_when_done": true })
    );
}
