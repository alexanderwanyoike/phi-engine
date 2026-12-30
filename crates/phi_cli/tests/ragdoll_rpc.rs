use std::process::Command;

#[test]
fn ragdoll_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-ragdoll-{}", std::process::id()));
    for args in [
        vec!["ragdoll", "8"],
        vec!["start-ragdoll", "8"],
        vec![
            "start-ragdoll",
            "8",
            "--strength",
            "0.6",
            "--from",
            "Spine02",
        ],
        vec!["stop-ragdoll", "8"],
        vec!["stop-ragdoll", "8", "--blend", "0.3"],
        vec!["set-rig", "8", r#"{"layers":["parts"],"parts":[]}"#],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["rpc", "--project"])
            .arg(&project)
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?}");
        assert!(stderr.contains("No game uses RPC"), "{args:?}: {stderr}");
    }
}

#[test]
fn invalid_ragdoll_arguments_are_refused_before_connecting() {
    for args in [
        vec!["ragdoll"],
        vec!["ragdoll", "8", "extra"],
        vec!["start-ragdoll", "no-id"],
        vec!["start-ragdoll", "8", "--strength"],
        vec!["start-ragdoll", "8", "--strength", "NaN"],
        vec!["start-ragdoll", "8", "--from", ""],
        vec!["stop-ragdoll", "8", "--blend", "inf"],
        vec!["stop-ragdoll", "8", "0.3"],
        vec!["set-rig", "8"],
        vec!["set-rig", "8", "not json"],
        vec!["set-rig", "8", "[]"],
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
