//! Tests the exit code of `phi run --screenshot`, which CI uses to check projects headless.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn run_screenshot(project: &str) -> (Output, PathBuf) {
    run_screenshot_with(project, project, &[])
}

/// `name` keeps the pictures of tests that run at the same time apart.
fn run_screenshot_with(project: &str, name: &str, options: &[&str]) -> (Output, PathBuf) {
    let picture = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    let _ = std::fs::remove_file(&picture);
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("run")
        .arg(fixture(project))
        .arg("--screenshot")
        .arg(&picture)
        .arg("--frames")
        .arg("10")
        .args(options)
        .output()
        .expect("the phi binary runs");
    (output, picture)
}

/// The width and height in the IHDR chunk, which is first in each PNG file.
fn png_size(picture: &Path) -> (u32, u32) {
    let bytes = std::fs::read(picture).expect("the picture");
    let number = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("4 bytes"));
    (number(16), number(20))
}

#[test]
fn a_script_error_makes_the_screenshot_run_fail_with_the_first_error() {
    let (output, _) = run_screenshot("screenshot_script_error");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    let report = stderr
        .lines()
        .find(|line| line.contains("a script failed"))
        .unwrap_or_else(|| panic!("no script error in stderr: {stderr}"));
    assert!(
        report.contains("This error is part of the screenshot test"),
        "{report}"
    );
    assert!(!report.contains("a later error"), "{report}");
}

#[test]
fn a_run_with_no_script_error_saves_the_picture() {
    let (output, picture) = run_screenshot("screenshot_ok");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(picture.is_file(), "no picture at {}", picture.display());
}

#[test]
fn the_size_option_sets_the_size_of_the_picture() {
    let (output, picture) =
        run_screenshot_with("screenshot_ok", "size_option", &["--size", "96x48"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert_eq!(png_size(&picture), (96, 48));
}

#[test]
fn a_wrong_size_stops_the_run_with_a_clear_error() {
    // The headless renderer makes no picture smaller than 16 pixels on a side.
    for size in ["96", "96x", "0x48", "8x48", "wide"] {
        let (output, picture) =
            run_screenshot_with("screenshot_ok", "wrong_size", &["--size", size]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(1),
            "--size {size}, stderr: {stderr}"
        );
        assert!(
            stderr.contains("WIDTHxHEIGHT"),
            "--size {size} gave no clear error: {stderr}"
        );
        assert!(!picture.exists(), "--size {size} made a picture");
    }
}

#[test]
fn a_missing_font_in_the_project_stops_the_run_with_its_path_and_the_cause() {
    let (output, picture) = run_screenshot("missing_font");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    let font = fixture("missing_font").join("fonts/Missing.ttf");
    assert!(
        stderr.contains(&font.display().to_string()),
        "no font path in stderr: {stderr}"
    );
    // The operating system gives the cause, and its words differ on each system, but not its number.
    assert!(
        stderr.contains("(os error 2)"),
        "no cause in stderr: {stderr}"
    );
    assert!(!picture.exists(), "the run made a picture");
}
