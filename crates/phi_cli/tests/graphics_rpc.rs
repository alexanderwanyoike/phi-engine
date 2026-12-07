use std::process::Command;

#[test]
fn malformed_graphics_json_reports_the_parse_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(["rpc", "set-graphics", "{"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("line 1 column 1"), "{stderr}");
}

#[test]
fn invalid_graphics_arguments_explain_the_expected_json_object() {
    for (args, message) in [
        (vec!["rpc", "set-graphics"], "give a graphics JSON object"),
        (
            vec!["rpc", "set-graphics", "[]"],
            "expected a graphics JSON object",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(message), "{stderr}");
    }
}
