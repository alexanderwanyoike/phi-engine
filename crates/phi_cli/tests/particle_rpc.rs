use std::process::Command;

#[test]
fn particle_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-particles-{}", std::process::id()));
    for args in [
        vec![
            "particles-set",
            "12",
            "--effect",
            "assets/effects/hit-burst.vfx",
            "--play",
            "--tint",
            "1,0.5,0.5,1",
            "--seed",
            "3",
            "--despawn-when-done",
        ],
        vec!["particles-set", "12", "--stop"],
        vec!["particles-clear", "12"],
        vec![
            "particles-emitter",
            "12",
            "sparks",
            "--set",
            r#"{"rate":20}"#,
        ],
        vec!["particles-emitter", "12", "sparks", "--reset"],
        vec!["particles-burst", "12", "sparks", "24"],
        vec!["particles-state", "12"],
        vec!["effects"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["rpc", "--project"])
            .arg(&project)
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("No game uses RPC"), "{args:?}: {stderr}");
    }
}

#[test]
fn invalid_particle_arguments_are_refused_before_connecting() {
    for args in [
        vec!["particles-set"],
        vec!["particles-set", "no-id"],
        vec!["particles-set", "12", "--effect"],
        vec!["particles-set", "12", "--effect", "assets/effects/a.png"],
        vec!["particles-set", "12", "--play", "--stop"],
        vec!["particles-set", "12", "--tint", "1,1,1"],
        vec!["particles-set", "12", "--tint", "1,1,1,NaN"],
        vec!["particles-set", "12", "--seed", "-1"],
        vec!["particles-set", "12", "--typo"],
        vec!["particles-clear", "12", "extra"],
        vec!["particles-emitter", "12"],
        vec!["particles-emitter", "12", "", "--reset"],
        vec!["particles-burst", "12", "", "1"],
        vec!["particles-emitter", "12", "sparks", "--set", "{bad"],
        vec!["particles-emitter", "12", "sparks", "--set", "[1]"],
        vec!["particles-emitter", "12", "sparks", "--reset", "--reset"],
        vec!["particles-burst", "12", "sparks"],
        vec!["particles-burst", "12", "sparks", "0"],
        vec!["particles-state"],
        vec!["effects", "extra"],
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
