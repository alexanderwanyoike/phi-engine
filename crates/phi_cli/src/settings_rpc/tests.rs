use serde_json::{json, Value};

use crate::rpc_args::request_of;
use crate::rpc_request_error::RpcRequestError;

/// The request of `phi rpc <command> <args>`.
fn request(command: &str, args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    request_of(&[&[command], args].concat())
}

#[test]
fn settings_set_sends_the_exact_rpc_fields() {
    for (args, params) in [
        (vec!["--text-scale", "1.5"], json!({ "text_scale": 1.5 })),
        (vec!["--vibration", "0.5"], json!({ "vibration": 0.5 })),
        (
            vec!["--vibration=0", "--text-scale", "2"],
            json!({ "text_scale": 2.0, "vibration": 0.0 }),
        ),
    ] {
        let sent = request("settings-set", &args).unwrap();
        assert_eq!(sent, ("settings.set", params), "{args:?}");
    }
}
