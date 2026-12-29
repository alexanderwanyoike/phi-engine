use serde_json::{json, Value};

use crate::rpc_args::request_of;
use crate::rpc_request_error::RpcRequestError;

/// The request of `phi rpc <command> <args>`.
fn request(command: &str, args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    request_of(&[&[command], args].concat())
}

#[test]
fn audio_commands_send_the_exact_rpc_fields() {
    for (command, args, method, params) in [
        ("audio-state", vec![], "audio.state", json!({})),
        (
            "audio-play",
            vec![
                "assets/sounds/theme.ogg",
                "--bus",
                "music",
                "--volume",
                "0.8",
                "--loop",
                "--fade-in",
                "2",
            ],
            "audio.play",
            json!({
                "path": "assets/sounds/theme.ogg", "bus": "music", "volume": 0.8,
                "loop": true, "fade_in_seconds": 2.0
            }),
        ),
        (
            "audio-play",
            vec!["assets/sounds/jump.wav"],
            "audio.play",
            json!({ "path": "assets/sounds/jump.wav" }),
        ),
        (
            "audio-stop",
            vec!["3", "--fade", "0.5"],
            "audio.stop",
            json!({ "id": 3, "fade_seconds": 0.5 }),
        ),
        ("audio-stop", vec!["3"], "audio.stop", json!({ "id": 3 })),
        (
            "audio-sound-volume",
            vec!["3", "0.25", "--seconds", "1"],
            "audio.set_sound_volume",
            json!({ "id": 3, "volume": 0.25, "seconds": 1.0 }),
        ),
        (
            "audio-volume",
            vec!["0.5"],
            "audio.set_volume",
            json!({ "volume": 0.5 }),
        ),
        (
            "audio-bus",
            vec!["music", "--volume", "0.5", "--seconds", "1"],
            "audio.set_bus",
            json!({ "bus": "music", "volume": 0.5, "seconds": 1.0 }),
        ),
        (
            "audio-bus",
            vec!["music", "--mute"],
            "audio.set_bus",
            json!({ "bus": "music", "muted": true }),
        ),
        (
            "audio-bus",
            vec!["music", "--unmute"],
            "audio.set_bus",
            json!({ "bus": "music", "muted": false }),
        ),
        (
            "audio-stop-bus",
            vec!["music", "--fade", "1"],
            "audio.stop_bus",
            json!({ "bus": "music", "fade_seconds": 1.0 }),
        ),
    ] {
        assert_eq!(
            request(command, &args).unwrap(),
            (method, params),
            "{command} {args:?}"
        );
    }
}
