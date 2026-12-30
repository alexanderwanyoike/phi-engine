use serde_json::{json, Value};

use crate::rpc_args::request_of;
use crate::rpc_request_error::RpcRequestError;

fn request(words: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    request_of(words)
}

#[test]
fn ragdoll_cli_sends_the_exact_rpc_fields() {
    assert_eq!(
        request(&["ragdoll", "8"]).unwrap(),
        ("ragdoll.state", json!({ "id": 8 }))
    );
    assert_eq!(
        request(&["start-ragdoll", "8"]).unwrap(),
        ("ragdoll.start", json!({ "id": 8 }))
    );
    assert_eq!(
        request(&[
            "start-ragdoll",
            "8",
            "--strength",
            "0.6",
            "--from",
            "Spine02"
        ])
        .unwrap(),
        (
            "ragdoll.start",
            json!({ "id": 8, "strength": 0.6, "from": "Spine02" })
        )
    );
    assert_eq!(
        request(&["stop-ragdoll", "8", "--blend", "0.3"]).unwrap(),
        ("ragdoll.stop", json!({ "id": 8, "blend": 0.3 }))
    );
    assert_eq!(
        request(&["set-rig", "8", r#"{"layers":["parts"],"parts":[]}"#]).unwrap(),
        (
            "ragdoll.set_rig",
            json!({ "id": 8, "rig": { "layers": ["parts"], "parts": [] } })
        )
    );
}
