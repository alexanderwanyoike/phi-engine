use serde_json::{json, Value};

use crate::rpc_args::request_of;
use crate::rpc_request_error::RpcRequestError;

/// The request of `phi rpc <command> <args>`.
fn request(command: &str, args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    request_of(&[&[command], args].concat())
}

#[test]
fn animation_cli_sends_the_exact_rpc_fields() {
    assert_eq!(
        request("play-clip", &["7", "Bend"]).unwrap(),
        ("animation.play", json!({"id":7,"clip":"Bend"}))
    );
    assert_eq!(
        request(
            "play-clip",
            &[
                "7",
                "Bend",
                "--from",
                "assets/models/body.glb",
                "--time",
                "0.25",
                "--speed",
                "0",
                "--crossfade",
                "0.5",
                "--loop"
            ]
        )
        .unwrap(),
        (
            "animation.play",
            json!({
                "id":7, "clip":"Bend", "from":"assets/models/body.glb",
                "time":0.25, "speed":0.0, "crossfade":0.5, "loop":true
            })
        )
    );
    assert_eq!(
        request("clip-state", &["7"]).unwrap(),
        ("animation.state", json!({"id":7}))
    );
}

#[test]
fn layer_cli_sends_the_exact_rpc_fields() {
    assert_eq!(
        request("play-clip", &["7", "Aim", "--layer", "upperBody"]).unwrap(),
        (
            "animation.play",
            json!({"id":7, "clip":"Aim", "layer":"upperBody"})
        )
    );
    assert_eq!(
        request("set-layer", &["7", "upperBody"]).unwrap(),
        ("animation.set_layer", json!({"id":7, "layer":"upperBody"}))
    );
    assert_eq!(
        request(
            "set-layer",
            &[
                "7",
                "upperBody",
                "--bones",
                "Spine01,Neck",
                "--weight",
                "0.5"
            ]
        )
        .unwrap(),
        (
            "animation.set_layer",
            json!({"id":7, "layer":"upperBody", "bones":["Spine01", "Neck"], "weight":0.5})
        )
    );
    assert_eq!(
        request("stop-layer", &["7", "upperBody"]).unwrap(),
        ("animation.stop", json!({"id":7, "layer":"upperBody"}))
    );
    assert_eq!(
        request("stop-layer", &["7", "upperBody", "--crossfade", "0.25"]).unwrap(),
        (
            "animation.stop",
            json!({"id":7, "layer":"upperBody", "crossfade":0.25})
        )
    );
}

#[test]
fn layer_cli_refuses_wrong_arguments() {
    for (command, args) in [
        ("set-layer", &["7"][..]),
        ("set-layer", &["7", "upperBody", "--bones"]),
        ("set-layer", &["7", "upperBody", "--bones", "Spine01,"]),
        ("set-layer", &["7", "upperBody", "--weight", "x"]),
        (
            "set-layer",
            &["7", "upperBody", "--weight", "1", "--weight", "1"],
        ),
        ("set-layer", &["7", "upperBody", "--crossfade", "1"]),
        ("stop-layer", &["7"]),
        ("stop-layer", &["7", "upperBody", "--crossfade", "-1"]),
        ("stop-layer", &["7", "upperBody", "--weight", "1"]),
        ("play-clip", &["7", "Aim", "--layer"]),
    ] {
        assert!(request(command, args).is_err(), "{command} {args:?}");
    }
}

#[test]
fn marker_cli_sends_the_exact_rpc_fields() {
    assert_eq!(
        request("markers", &["7"]).unwrap(),
        ("animation.markers", json!({"id":7}))
    );
    assert_eq!(
        request(
            "set-markers",
            &["7", "Right_Hook", r#"{"contact":0.4,"step":[0.1,0.6]}"#]
        )
        .unwrap(),
        (
            "animation.set_markers",
            json!({"id":7, "clip":"Right_Hook", "markers":{"contact":0.4,"step":[0.1,0.6]}})
        )
    );
    assert_eq!(
        request(
            "set-markers",
            &["7", "Crusher", "{}", "--from", "assets/models/moves.glb"]
        )
        .unwrap(),
        (
            "animation.set_markers",
            json!({"id":7, "clip":"Crusher", "markers":{}, "from":"assets/models/moves.glb"})
        )
    );
}

#[test]
fn marker_cli_refuses_wrong_arguments() {
    for (command, args) in [
        ("markers", &[][..]),
        ("markers", &["7", "extra"]),
        ("set-markers", &["7", "Right_Hook"]),
        ("set-markers", &["7", "", "{}"]),
        ("set-markers", &["7", "Right_Hook", "not json"]),
        ("set-markers", &["7", "Right_Hook", "[0.4]"]),
        ("set-markers", &["7", "Right_Hook", "{}", "--from"]),
        (
            "set-markers",
            &["7", "Right_Hook", "{}", "--from", "assets/a.png"],
        ),
        ("set-markers", &["7", "Right_Hook", "{}", "--typo"]),
    ] {
        assert!(request(command, args).is_err(), "{command} {args:?}");
    }
}
