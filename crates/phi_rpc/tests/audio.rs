//! Tests the audio methods of the RPC, with no audio device.

use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_audio::{AudioPlugin, AudioSettings};
use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use serde_json::{json, Value};

const JUMP: &str = "assets/sounds/jump.wav";
const MISSING: &str = "assets/sounds/missing.wav";
const FRAME: f32 = 1.0 / 60.0;
/// The JSON-RPC code of a method that failed.
const SERVER_ERROR: i32 = -32000;

/// A headless app with the buses `effects` and `music` and the sound file `JUMP`.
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
            serde_json::from_value(json!({ "buses": { "effects": {}, "music": {} } })).unwrap();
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

    /// Plays a sound and gives its ID.
    fn play(&mut self, params: Value) -> Value {
        self.call("audio.play", params)["id"].clone()
    }

    /// The error message and the JSON-RPC code of a call that must fail.
    fn refuse(&mut self, method: &str, params: Value) -> (String, i32) {
        let error = self
            .rpc
            .dispatch_with_code(&mut self.app, method, params)
            .expect_err("the call must fail");
        (error.message, error.code)
    }
}

fn assert_near(actual: &Value, expected: f64) {
    let actual = actual.as_f64().expect("a number");
    assert!(
        (actual - expected).abs() < 1e-4,
        "{actual} is not {expected}"
    );
}

#[test]
fn an_agent_reads_the_output_volume_of_a_sound_after_the_bus_and_the_sound_volume() {
    let mut audio = AudioRpc::new();
    let played = audio.call(
        "audio.play",
        json!({ "path": JUMP, "bus": "music", "volume": 0.8, "loop": true }),
    );
    audio.call("audio.set_bus", json!({ "bus": "music", "volume": 0.5 }));
    audio.app.tick(FRAME);

    let state = audio.call("audio.state", json!({}));
    let sound = &state["sounds"][0];
    assert_eq!(sound["id"], played["id"]);
    assert_eq!(sound["bus"], "music");
    let output = sound["output_volume"].as_f64().expect("an output volume");
    assert!((output - 0.4).abs() < 1e-6, "output volume {output}");
}

#[test]
fn audio_state_gives_the_output_the_master_volume_and_each_bus_and_sound() {
    let mut audio = AudioRpc::new();
    let id = audio.play(json!({ "path": JUMP, "bus": "music", "volume": 0.8, "loop": true }));
    audio.call(
        "audio.set_bus",
        json!({ "bus": "music", "volume": 0.0, "seconds": 2.0 }),
    );
    audio.app.tick(FRAME);
    audio.app.tick(FRAME);

    let state = audio.call("audio.state", json!({}));
    assert_eq!(state["output"], "none");
    assert_eq!(state["volume"], 1.0);
    assert_eq!(
        state["buses"][0],
        json!({ "name": "effects", "volume": 1.0, "muted": false, "fade": null })
    );
    let music = &state["buses"][1];
    assert_eq!(music["name"], "music");
    assert_eq!(music["muted"], false);
    assert_eq!(music["fade"]["to"], 0.0);
    assert_near(&music["fade"]["seconds_left"], 2.0 - 2.0 * f64::from(FRAME));
    let sound = &state["sounds"][0];
    assert_eq!(sound["id"], id);
    assert_eq!(sound["path"], JUMP);
    assert_eq!(sound["state"], "playing");
    assert_eq!(sound["loop"], true);
    assert_near(&sound["volume"], 0.8);
    assert_near(&sound["seconds"], 2.0 * f64::from(FRAME));
}

#[test]
fn audio_set_bus_mutes_and_unmutes_a_bus() {
    let mut audio = AudioRpc::new();
    audio.play(json!({ "path": JUMP, "bus": "music", "volume": 0.8, "loop": true }));
    let state = audio.call("audio.set_bus", json!({ "bus": "music", "muted": true }));
    assert_eq!(state["buses"][1]["muted"], true);
    assert_near(&state["sounds"][0]["output_volume"], 0.0);
    let state = audio.call("audio.set_bus", json!({ "bus": "music", "muted": false }));
    assert_near(&state["sounds"][0]["output_volume"], 0.8);
}

#[test]
fn audio_play_refuses_a_path_that_is_not_a_sound_file_of_assets() {
    let mut audio = AudioRpc::new();
    for path in [
        "assets/images/a.png",
        "sounds/jump.wav",
        "assets/../jump.wav",
    ] {
        let (message, code) = audio.refuse("audio.play", json!({ "path": path }));
        assert_eq!(code, INVALID_PARAMS, "{path}: {message}");
    }
}

#[test]
fn audio_play_gives_the_load_error_of_the_file() {
    let mut audio = AudioRpc::new();
    let (message, code) = audio.refuse("audio.play", json!({ "path": MISSING }));
    assert_eq!(code, SERVER_ERROR);
    assert!(message.contains(MISSING), "{message}");
    assert_eq!(audio.call("audio.state", json!({}))["sounds"], json!([]));
}
