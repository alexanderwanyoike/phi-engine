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
