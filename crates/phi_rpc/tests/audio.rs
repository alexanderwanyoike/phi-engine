//! Tests the audio methods of the RPC, with no audio device.

use std::path::Path;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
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
fn audio_stop_ends_a_sound_at_once_or_after_its_fade() {
    let mut audio = AudioRpc::new();
    let faded = audio.play(json!({ "path": JUMP, "loop": true }));
    let at_once = audio.play(json!({ "path": JUMP, "loop": true }));
    audio.app.tick(FRAME);

    let state = audio.call("audio.stop", json!({ "id": faded, "fade_seconds": 1.0 }));
    assert_eq!(state["sounds"][0]["state"], "stopping");
    let state = audio.call("audio.stop", json!({ "id": at_once }));
    assert_eq!(state["sounds"].as_array().unwrap().len(), 1);
    assert_eq!(state["sounds"][0]["id"], faded);
}

#[test]
fn audio_set_sound_volume_sets_or_fades_the_volume_of_a_sound() {
    let mut audio = AudioRpc::new();
    let id = audio.play(json!({ "path": JUMP, "loop": true }));
    let state = audio.call(
        "audio.set_sound_volume",
        json!({ "id": id, "volume": 0.25 }),
    );
    assert_near(&state["sounds"][0]["volume"], 0.25);

    audio.call(
        "audio.set_sound_volume",
        json!({ "id": id, "volume": 1.0, "seconds": 1.0 }),
    );
    for _ in 0..60 {
        audio.app.tick(FRAME);
    }
    assert_near(
        &audio.call("audio.state", json!({}))["sounds"][0]["volume"],
        1.0,
    );
}

#[test]
fn audio_set_volume_scales_the_output_volume_of_each_sound() {
    let mut audio = AudioRpc::new();
    audio.play(json!({ "path": JUMP, "volume": 0.8, "loop": true }));
    let state = audio.call("audio.set_volume", json!({ "volume": 0.5 }));
    assert_near(&state["volume"], 0.5);
    assert_near(&state["sounds"][0]["output_volume"], 0.4);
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
fn audio_stop_bus_stops_only_the_sounds_of_the_bus() {
    let mut audio = AudioRpc::new();
    audio.play(json!({ "path": JUMP, "bus": "music", "loop": true }));
    audio.play(json!({ "path": JUMP, "bus": "music", "loop": true }));
    let alone = audio.play(json!({ "path": JUMP, "loop": true }));
    let state = audio.call("audio.stop_bus", json!({ "bus": "music" }));
    assert_eq!(state["sounds"].as_array().unwrap().len(), 1);
    assert_eq!(state["sounds"][0]["id"], alone);
}

#[test]
fn an_unknown_bus_gives_the_names_of_phi_toml() {
    let mut audio = AudioRpc::new();
    for (method, params) in [
        ("audio.play", json!({ "path": JUMP, "bus": "musik" })),
        ("audio.set_bus", json!({ "bus": "musik", "volume": 0.5 })),
        ("audio.stop_bus", json!({ "bus": "musik" })),
    ] {
        let (message, code) = audio.refuse(method, params);
        assert_eq!(code, INVALID_PARAMS, "{method}");
        assert!(
            message.starts_with("phi.toml has no audio bus musik.")
                && message.contains("Did you mean music?"),
            "{method}: {message}"
        );
    }
    assert_eq!(audio.call("audio.state", json!({}))["sounds"], json!([]));
}

#[test]
fn a_bad_bus_name_volume_or_time_is_an_invalid_param() {
    let mut audio = AudioRpc::new();
    let id = audio.play(json!({ "path": JUMP, "loop": true }));
    let volume = "volume needs a finite value of 0 or more, such as 0.8. It got -1.";
    let seconds = "seconds needs a finite value of 0 or more, such as 0.5. It got -1.";
    for (method, params, expected) in [
        (
            "audio.set_bus",
            json!({ "bus": "Music Bus" }),
            "\"Music Bus\" needs 1 to 32 letters, digits, _ or -, starting with a letter, such as music.",
        ),
        ("audio.set_volume", json!({ "volume": -1 }), volume),
        ("audio.set_bus", json!({ "bus": "music", "volume": -1 }), volume),
        ("audio.play", json!({ "path": JUMP, "volume": -1 }), volume),
        (
            "audio.set_sound_volume",
            json!({ "id": id, "volume": -1 }),
            volume,
        ),
        ("audio.set_bus", json!({ "bus": "music", "seconds": -1 }), seconds),
        ("audio.play", json!({ "path": JUMP, "fade_in_seconds": -1 }), seconds),
        ("audio.stop", json!({ "id": id, "fade_seconds": -1 }), seconds),
        ("audio.stop_bus", json!({ "bus": "music", "fade_seconds": -1 }), seconds),
        (
            "audio.set_sound_volume",
            json!({ "id": id, "volume": 1, "seconds": -1 }),
            seconds,
        ),
    ] {
        assert_eq!(
            audio.refuse(method, params),
            (expected.to_owned(), INVALID_PARAMS),
            "{method}"
        );
    }
}

#[test]
fn an_unknown_sound_id_tells_the_agent_to_read_audio_state() {
    let mut audio = AudioRpc::new();
    let ended = audio.play(json!({ "path": JUMP, "loop": true }));
    audio.call("audio.stop", json!({ "id": ended }));
    for (method, params) in [
        ("audio.stop", json!({ "id": 42 })),
        ("audio.set_sound_volume", json!({ "id": 42, "volume": 0.5 })),
    ] {
        let (message, code) = audio.refuse(method, params);
        assert_eq!(
            message,
            "no sound with ID 42 plays. audio.state (in MCP audio_state) lists the sounds."
        );
        assert_eq!(code, SERVER_ERROR, "{method}");
    }
    for (method, params) in [
        ("audio.stop", json!({ "id": ended })),
        (
            "audio.set_sound_volume",
            json!({ "id": ended, "volume": 0.5 }),
        ),
    ] {
        let (message, _) = audio.refuse(method, params);
        assert_eq!(
            message,
            format!(
                "no sound with ID {ended} plays. audio.state (in MCP audio_state) lists the \
                 sounds."
            ),
            "{method}"
        );
    }
}

#[test]
fn audio_play_refuses_a_path_that_is_not_a_sound_file_of_assets() {
    let mut audio = AudioRpc::new();
    for path in [
        "assets/images/a.png",
        "assets/sounds/a.mp3",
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

#[test]
fn audio_play_checks_the_bus_before_it_loads_the_file_or_takes_an_id() {
    let mut audio = AudioRpc::new();
    let (message, code) = audio.refuse("audio.play", json!({ "path": MISSING, "bus": "musik" }));
    assert_eq!(code, INVALID_PARAMS);
    assert!(message.contains("Did you mean music?"), "{message}");

    audio.refuse("audio.play", json!({ "path": JUMP, "bus": "musik" }));
    let server = audio.app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(server.state(&AssetPath::new(JUMP).unwrap()), None);
    assert_eq!(audio.play(json!({ "path": JUMP })), 1);
}

#[test]
fn audio_state_gives_null_as_the_bus_of_a_sound_with_no_bus() {
    let mut audio = AudioRpc::new();
    audio.play(json!({ "path": JUMP, "loop": true }));
    let state = audio.call("audio.state", json!({}));
    assert_eq!(state["sounds"][0]["bus"], Value::Null);
}

#[test]
fn audio_set_volume_takes_a_volume_above_1() {
    let mut audio = AudioRpc::new();
    audio.play(json!({ "path": JUMP, "volume": 0.5, "loop": true }));
    let state = audio.call("audio.set_volume", json!({ "volume": 1.5 }));
    assert_near(&state["volume"], 1.5);
    assert_near(&state["sounds"][0]["output_volume"], 0.75);
}

#[test]
fn audio_set_bus_refuses_a_call_that_changes_nothing() {
    let mut audio = AudioRpc::new();
    let needs_a_change = "audio.set_bus (in MCP audio_set_bus) needs volume or muted, such as \
                          {\"bus\": \"music\", \"volume\": 0.5}.";
    let needs_volume = "audio.set_bus (in MCP audio_set_bus): seconds is the fade time of \
                        volume, so it needs volume.";
    for (params, expected) in [
        (json!({ "bus": "music" }), needs_a_change),
        (json!({ "bus": "music", "seconds": 2.0 }), needs_volume),
        (
            json!({ "bus": "music", "muted": true, "seconds": 2.0 }),
            needs_volume,
        ),
    ] {
        assert_eq!(
            audio.refuse("audio.set_bus", params.clone()),
            (expected.to_owned(), INVALID_PARAMS),
            "{params}"
        );
    }
    let music = &audio.call("audio.state", json!({}))["buses"][1];
    assert_eq!(music["muted"], false);
    assert_eq!(music["fade"], Value::Null);
}

#[test]
fn audio_set_sound_volume_keeps_the_stop_fade_of_a_stopping_sound() {
    let mut audio = AudioRpc::new();
    let id = audio.play(json!({ "path": JUMP, "loop": true }));
    audio.app.tick(FRAME);
    audio.call("audio.stop", json!({ "id": id, "fade_seconds": 1.0 }));
    audio.app.tick(FRAME);
    let before = audio.call("audio.state", json!({}))["sounds"][0]["volume"]
        .as_f64()
        .unwrap();
    let state = audio.call("audio.set_sound_volume", json!({ "id": id, "volume": 1.0 }));
    let sound = &state["sounds"][0];
    assert_eq!(sound["state"], "stopping");
    assert!(sound["volume"].as_f64().unwrap() <= before, "{sound}");
    audio.app.tick(FRAME);
    let after = &audio.call("audio.state", json!({}))["sounds"][0];
    assert!(after["volume"].as_f64().unwrap() < before, "{after}");
}

#[test]
fn a_stop_with_a_fade_ends_a_sound_that_did_not_start_at_once() {
    let mut audio = AudioRpc::new();
    let id = audio.play(json!({ "path": JUMP, "loop": true }));
    let state = audio.call("audio.stop", json!({ "id": id, "fade_seconds": 1.0 }));
    assert_eq!(state["sounds"], json!([]));
}
