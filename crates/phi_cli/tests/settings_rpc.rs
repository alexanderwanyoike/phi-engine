use std::process::Command;

#[test]
fn settings_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-settings-{}", std::process::id()));
    for args in [
        vec!["settings-state"],
        vec!["settings-set", "--text-scale", "1.5"],
        vec!["settings-set", "--text-scale=2"],
        vec!["settings-set", "--vibration", "0.5"],
        vec!["settings-set", "--vibration=0"],
        vec!["settings-set", "--text-scale", "1.5", "--vibration", "1"],
        vec!["settings-save"],
        vec!["settings-reset"],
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
fn a_bad_settings_argument_gives_the_reason_before_a_connection() {
    let invalid = "invalid RPC command or argument";
    for (args, text) in [
        (vec!["settings-state", "1.5"], invalid),
        (vec!["settings-reset", "now"], invalid),
        (vec!["settings-set"], invalid),
        (vec!["settings-set", "1.5"], invalid),
        (vec!["settings-set", "--text-scale", "large"], invalid),
        (vec!["settings-set", "--text-scale", "NaN"], invalid),
        (
            vec!["settings-set", "--text-scale", "1", "--text-scale", "2"],
            invalid,
        ),
        (vec!["settings-set", "--text-scale"], invalid),
        (vec!["settings-set", "--vibration", "strong"], invalid),
        (vec!["settings-set", "--vibration", "1.5"], invalid),
        (
            vec!["settings-set", "--vibration", "0", "--vibration", "1"],
            invalid,
        ),
        (vec!["settings-set", "--text-scale="], "needs a value"),
        (vec!["settings-set", "--text-size", "2"], "unknown flag"),
        (vec!["settings-save", "--text-scale", "2"], "unknown flag"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("rpc")
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?}");
        let line = stderr.lines().next().unwrap_or_default();
        assert!(line.contains(text), "{args:?}: {stderr}");
    }
}

#[test]
fn the_help_lists_the_settings_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_phi")).output().unwrap();
    let help = String::from_utf8_lossy(&output.stderr);
    assert!(
        help.contains(
            "settings-state | settings-set [--text-scale <1 to 2>] [--vibration <0 to 1>]"
        ),
        "{help}"
    );
    assert!(help.contains("settings-reset"), "{help}");
}
