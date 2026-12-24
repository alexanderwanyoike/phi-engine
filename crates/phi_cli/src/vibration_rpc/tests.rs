use super::*;
use crate::flags::split_words;

/// `request` with the arguments split as `phi rpc` splits them.
fn request(command: &str, args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    super::request(command, &split_words(args))
}

#[test]
fn the_vibration_commands_send_the_exact_rpc_fields() {
    for (command, args, sent) in [
        ("vibration", vec![], ("input.vibration", json!({}))),
        (
            "stop-vibration",
            vec![],
            ("input.stop_vibration", json!({})),
        ),
        (
            "vibrate",
            vec!["--strength", "0.5", "--seconds", "0.2"],
            ("input.vibrate", json!({ "strength": 0.5, "seconds": 0.2 })),
        ),
        (
            "vibrate",
            vec!["--seconds=1", "--high=0", "--low", "0.75"],
            (
                "input.vibrate",
                json!({ "low": 0.75, "high": 0.0, "seconds": 1.0 }),
            ),
        ),
    ] {
        assert_eq!(request(command, &args).unwrap(), sent, "{command} {args:?}");
    }
}
