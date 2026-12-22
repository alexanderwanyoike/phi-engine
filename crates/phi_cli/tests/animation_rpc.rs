use std::process::Command;

#[test]
fn animation_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-animation-{}", std::process::id()));
    for args in [
        vec!["play-clip", "7", "Bend"],
        vec![
            "play-clip",
            "7",
            "Bend",
            "--from",
            "assets/models/actor.glb",
            "--time",
            "0.25",
            "--speed",
            "0",
            "--crossfade",
            "0.1",
            "--loop",
        ],
        vec!["clip-state", "7"],
        vec!["play-clip", "7", "Aim", "--layer", "upperBody"],
        vec![
            "set-layer",
            "7",
            "upperBody",
            "--bones",
            "Spine01,Neck",
            "--weight",
            "0.5",
        ],
        vec!["stop-layer", "7", "upperBody", "--crossfade", "0.15"],
        vec!["markers", "7"],
        vec!["set-markers", "7", "Right_Hook", r#"{"contact":0.4}"#],
        vec![
            "set-markers",
            "7",
            "Crusher",
            "{}",
            "--from",
            "assets/models/moves.glb",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["rpc", "--project"])
            .arg(&project)
            .args(args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("No game uses RPC"), "{stderr}");
    }
}

#[test]
fn invalid_animation_arguments_are_refused_before_connecting() {
    for args in [
        vec!["play-clip", "7"],
        vec!["play-clip", "no-id", "Bend"],
        vec!["play-clip", "7", ""],
        vec!["play-clip", "7", "Bend", "--time"],
        vec!["play-clip", "7", "Bend", "--speed", "NaN"],
        vec!["play-clip", "7", "Bend", "--time", "-0.5"],
        vec!["play-clip", "7", "Bend", "--crossfade", "inf"],
        vec!["play-clip", "7", "Bend", "--loop", "--loop"],
        vec!["play-clip", "7", "Bend", "--speed", "1", "--speed", "2"],
        vec!["play-clip", "7", "Bend", "--from", "assets/example.png"],
        vec!["clip-state", "7", "extra"],
        vec!["clip-state"],
        vec!["set-layer", "7"],
        vec!["set-layer", "7", "upperBody", "--bones", "Spine01,"],
        vec!["stop-layer", "7", "upperBody", "--crossfade", "-1"],
        vec!["markers"],
        vec!["set-markers", "7", "Right_Hook", "not json"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("rpc")
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?}");
        assert!(
            stderr.contains("invalid RPC command or argument"),
            "{args:?}: {stderr}"
        );
    }
}

#[test]
fn set_markers_refuses_a_marker_two_times_with_its_path() {
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(["rpc", "set-markers", "7", "Right_Hook"])
        .arg(r#"{"contact":0.4,"contact":0.5}"#)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        stderr.contains(r#"contact: the object has the key "contact" two times"#),
        "{stderr}"
    );
}
