use std::process::Command;

#[test]
fn save_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-saves-{}", std::process::id()));
    for args in [
        vec!["saves-list"],
        vec!["saves-read", "progress"],
        vec!["saves-read", "progress", "--slot", "pip"],
        vec![
            "saves-write",
            "progress",
            "--version",
            "2",
            "--data",
            r#"{"level":7}"#,
        ],
        vec![
            "saves-write",
            "progress",
            "--slot=pip",
            "--data=[1]",
            "--version=1",
        ],
        vec!["saves-delete", "progress"],
        vec!["saves-delete", "progress", "--slot", "pip"],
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
fn a_bad_save_argument_gives_the_reason_before_a_connection() {
    let write = |data| vec!["saves-write", "progress", "--version", "1", "--data", data];
    let invalid = "invalid RPC command or argument";
    for (args, text) in [
        (vec!["saves-list", "progress"], invalid),
        (vec!["saves-read"], invalid),
        (vec!["saves-read", "progress", "pip"], invalid),
        (
            vec!["saves-read", "progress", "--slot", "a", "--slot", "b"],
            invalid,
        ),
        (vec!["saves-write", "progress", "--version", "1"], invalid),
        (vec!["saves-write", "progress", "--data", "{}"], invalid),
        (
            vec!["saves-write", "progress", "--version", "0", "--data", "{}"],
            invalid,
        ),
        (vec!["saves-read", "../other"], "../other"),
        (vec!["saves-delete", "progress", "--slot", "nul"], "nul"),
        (write(r#"{"level":1,"level":2}"#), "level"),
        (
            write(r#"{"name":"\ud83d"}"#),
            "name: unexpected end of hex escape",
        ),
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
