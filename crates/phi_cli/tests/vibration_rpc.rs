//! Tests the arguments of the vibration commands. No test connects to a game.

use std::process::Command;

#[test]
fn vibration_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-vibration-{}", std::process::id()));
    for args in [
        vec!["vibration"],
        vec!["vibrate", "--strength", "0.5", "--seconds", "0.2"],
        vec!["vibrate", "--seconds=0.2", "--strength=1"],
        vec!["vibrate", "--low", "0.8", "--high", "0", "--seconds", "5"],
        vec!["stop-vibration"],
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
fn a_bad_vibration_argument_gives_the_reason_before_a_connection() {
    let invalid = "invalid RPC command or argument";
    for (args, text) in [
        (vec!["vibration", "now"], invalid),
        (vec!["stop-vibration", "all"], invalid),
        (vec!["vibrate"], invalid),
        (vec!["vibrate", "--strength", "0.5"], invalid),
        (vec!["vibrate", "--seconds", "0.2"], invalid),
        (
            vec![
                "vibrate",
                "--strength",
                "0.5",
                "--low",
                "0.5",
                "--seconds",
                "0.2",
            ],
            invalid,
        ),
        (vec!["vibrate", "--low", "0.5", "--seconds", "0.2"], invalid),
        (
            vec!["vibrate", "--high", "0.5", "--seconds", "0.2"],
            invalid,
        ),
        (
            vec!["vibrate", "--strength", "1.5", "--seconds", "0.2"],
            invalid,
        ),
        (
            vec!["vibrate", "--strength", "strong", "--seconds", "0.2"],
            invalid,
        ),
        (
            vec!["vibrate", "--strength", "0.5", "--seconds", "0"],
            invalid,
        ),
        (
            vec!["vibrate", "--strength", "0.5", "--seconds", "6"],
            invalid,
        ),
        (
            vec![
                "vibrate",
                "--strength",
                "0.5",
                "--strength",
                "1",
                "--seconds",
                "0.2",
            ],
            invalid,
        ),
        (
            vec!["vibrate", "--strength=", "--seconds", "0.2"],
            "needs a value",
        ),
        (
            vec!["vibrate", "--level", "0.5", "--seconds", "0.2"],
            "unknown flag",
        ),
        (vec!["vibration", "--strength", "0.5"], "unknown flag"),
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
fn the_help_lists_the_vibration_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_phi")).output().unwrap();
    let help = String::from_utf8_lossy(&output.stderr);
    assert!(
        help.contains(
            "vibration | vibrate (--strength <0 to 1> | --low <0 to 1> --high <0 to 1>) --seconds <s> | stop-vibration"
        ),
        "{help}"
    );
}
