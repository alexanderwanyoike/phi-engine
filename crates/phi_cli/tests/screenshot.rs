//! Tests the exit code of `phi run --screenshot`, which CI uses to check projects headless.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn run_screenshot(project: &str) -> (Output, PathBuf) {
    let picture = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{project}.png"));
    let _ = std::fs::remove_file(&picture);
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("run")
        .arg(fixture(project))
        .arg("--screenshot")
        .arg(&picture)
        .arg("--frames")
        .arg("10")
        .output()
        .expect("the phi binary runs");
    (output, picture)
}

/// The first error is usually the cause, and the later errors are often only its effects.
#[test]
fn a_script_error_makes_the_screenshot_run_fail_with_the_first_error() {
    let (output, _) = run_screenshot("screenshot_script_error");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.contains("a script failed: JavaScript runtime error: component step error: Error: This error is part of the screenshot test"),
        "stderr: {stderr}"
    );
}

#[test]
fn a_run_with_no_script_error_saves_the_picture() {
    let (output, picture) = run_screenshot("screenshot_ok");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(picture.is_file(), "no picture at {}", picture.display());
}
