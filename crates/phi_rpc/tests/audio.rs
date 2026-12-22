//! Tests the audio methods of the RPC, with no audio device.

use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_audio::{AudioPlugin, AudioSettings};
use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

const JUMP: &str = "assets/sounds/jump.wav";

/// A headless app with the bus `music` and the sound file `JUMP`.
struct AudioRpc {
    app: App,
    rpc: RpcDispatcher,
}

impl AudioRpc {
    fn new() -> Self {
        let reader = MemoryReader::default();
        reader
            .insert(
                JUMP,
                include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
            )
            .unwrap();
        let settings: AudioSettings =
            serde_json::from_value(json!({ "buses": { "music": {} } })).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .insert_resource(settings)
            .add_plugin(AudioPlugin { headless: true });
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app,
            rpc: RpcDispatcher::new(64, 64, folder),
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.rpc
            .dispatch(&mut self.app, method, params)
            .unwrap_or_else(|error| panic!("{method} failed: {error}"))
    }
}

#[test]
fn an_agent_reads_the_output_volume_of_a_sound_after_the_bus_and_the_sound_volume() {
    let mut audio = AudioRpc::new();
    let played = audio.call(
        "audio.play",
        json!({ "path": JUMP, "bus": "music", "volume": 0.8, "loop": true }),
    );
    audio.call("audio.set_bus", json!({ "bus": "music", "volume": 0.5 }));
    audio.app.tick(1.0 / 60.0);

    let state = audio.call("audio.state", json!({}));
    let sound = &state["sounds"][0];
    assert_eq!(sound["id"], played["id"]);
    assert_eq!(sound["bus"], "music");
    let output = sound["output_volume"].as_f64().expect("an output volume");
    assert!((output - 0.4).abs() < 1e-6, "output volume {output}");
}
