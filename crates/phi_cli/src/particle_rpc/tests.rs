use serde_json::{json, Value};

use crate::rpc_args::request_of;
use crate::rpc_request_error::RpcRequestError;

/// The request of `phi rpc <command> <args>`.
fn request(command: &str, args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    request_of(&[&[command], args].concat())
}

#[test]
fn particle_cli_sends_the_exact_rpc_fields() {
    assert_eq!(
        request(
            "particles-set",
            &[
                "12",
                "--effect",
                "assets/effects/hit-burst.vfx",
                "--stop",
                "--tint",
                "1,0.5,0.5,1",
                "--seed",
                "3",
                "--despawn-when-done"
            ]
        )
        .unwrap(),
        (
            "particles.set",
            json!({
                "id": 12, "effect": "assets/effects/hit-burst.vfx", "playing": false,
                "tint": [1.0, 0.5, 0.5, 1.0], "seed": 3, "despawn_when_done": true
            })
        )
    );
    assert_eq!(
        request("particles-set", &["12", "--play"]).unwrap(),
        ("particles.set", json!({ "id": 12, "playing": true }))
    );
    assert_eq!(
        request("particles-set", &["12", "--reset"]).ok(),
        Some(("particles.set", json!({ "id": 12, "reset": true })))
    );
    assert_eq!(
        request("particles-clear", &["12"]).unwrap(),
        ("particles.clear", json!({ "id": 12 }))
    );
    assert_eq!(
        request(
            "particles-emitter",
            &["12", "sparks", "--set", r#"{"rate":20}"#, "--reset"]
        )
        .unwrap(),
        (
            "particles.set_emitter",
            json!({ "id": 12, "emitter": "sparks", "set": { "rate": 20 }, "reset": true })
        )
    );
    assert_eq!(
        request("particles-burst", &["12", "sparks", "24"]).unwrap(),
        (
            "particles.burst",
            json!({ "id": 12, "emitter": "sparks", "count": 24 })
        )
    );
    assert_eq!(
        request("particles-state", &["12"]).unwrap(),
        ("particles.state", json!({ "id": 12 }))
    );
    assert_eq!(
        request("effects", &[]).unwrap(),
        ("particles.effects", json!({}))
    );
}
