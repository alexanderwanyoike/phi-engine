use serde_json::json;

use crate::rpc_args::request_of;
use crate::rpc_request_error::RpcRequestError;

#[test]
fn cloth_cli_sends_the_exact_rpc_fields() {
    assert_eq!(
        request_of(&["cloth", "8"]).unwrap(),
        ("cloth.state", json!({ "id": 8 }))
    );
    assert_eq!(
        request_of(&[
            "set-cloth",
            "8",
            "tail_a",
            "--set",
            r#"{"stretch_stiffness":0.8}"#
        ])
        .unwrap(),
        (
            "cloth.set",
            json!({ "id": 8, "cloth": "tail_a", "set": { "stretch_stiffness": 0.8 } })
        )
    );
    assert_eq!(
        request_of(&["set-cloth", "8", "tail_a", "--enabled", "false"]).unwrap(),
        (
            "cloth.set",
            json!({ "id": 8, "cloth": "tail_a", "enabled": false })
        )
    );
    assert_eq!(
        request_of(&["set-cloth", "8", "tail_b", "--reset", "--enabled", "true"]).unwrap(),
        (
            "cloth.set",
            json!({ "id": 8, "cloth": "tail_b", "reset": true, "enabled": true })
        )
    );
}

#[test]
fn a_wrong_cloth_command_gives_the_usage_error() {
    for words in [
        &["cloth"][..],
        &["set-cloth", "8"],
        &["set-cloth", "8", ""],
        &["set-cloth", "8", "tail_a", "--enabled", "off"],
        &["set-cloth", "x", "tail_a", "--reset"],
    ] {
        assert!(
            matches!(request_of(words), Err(RpcRequestError::InvalidArguments)),
            "{words:?}"
        );
    }
}
