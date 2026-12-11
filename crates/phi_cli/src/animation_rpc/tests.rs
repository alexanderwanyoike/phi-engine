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
