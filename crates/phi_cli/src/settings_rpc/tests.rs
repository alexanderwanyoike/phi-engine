use super::*;
use crate::flags::split_words;

/// `request` with the arguments split as `phi rpc` splits them.
fn request(command: &str, args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    super::request(command, &split_words(args))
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
