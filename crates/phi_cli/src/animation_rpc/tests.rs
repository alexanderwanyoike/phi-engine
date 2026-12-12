use super::*;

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
