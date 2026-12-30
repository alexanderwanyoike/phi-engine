//! Tests the exit code of `phi run --screenshot`, which CI uses to check projects headless.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
use fixture_copy::{copy_folder, fresh_copy};

fn run_screenshot(project: &str) -> (Output, PathBuf) {
    run_screenshot_with(project, project, &[])
}

/// `name` keeps the pictures of tests that run at the same time apart.
fn run_screenshot_with(project: &str, name: &str, options: &[&str]) -> (Output, PathBuf) {
    let picture = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    let _ = std::fs::remove_file(&picture);
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("run")
        .arg(fresh_copy(project, &format!("screenshot_{name}")))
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

/// The start of the error of a render texture above the limit. The limit depends on the GPU.
const TOO_LARGE: &str =
    "render texture \"huge\" in phi.toml has size 65536 by 16, but this GPU permits at most";

#[test]
fn a_render_texture_above_the_gpu_limit_makes_the_screenshot_run_fail_with_its_name_and_size() {
    let (output, _) = run_screenshot("huge_render_texture");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains(TOO_LARGE), "stderr: {stderr}");
}

#[test]
fn a_run_with_no_script_error_saves_the_picture() {
    let (output, picture) = run_screenshot("screenshot_ok");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(picture.is_file(), "no picture at {}", picture.display());
}

#[test]
fn frames_after_a_preload_run_game_time_in_each_run() {
    // The large image takes longer to load than the 10 frames take to run, so a run that
    // counts the frames of the loading wait stops before the game time of frame 10. A fast
    // computer can load it in time, so `playtest_load_wait.rs` of phi_rpc, with its slow
    // reader, is the dependable guard.
    let (output, _) = run_screenshot("screenshot_preload");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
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
    let font = copy_folder("screenshot_missing_font").join("fonts/Missing.ttf");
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

/// The colour of the oil bar fill and the default text colour of the HUD fixture, as sRGB bytes.
const OIL: [u8; 3] = [217, 138, 79];
const TEXT: [u8; 3] = [242, 238, 230];

fn is_near(pixel: &image::Rgba<u8>, color: [u8; 3]) -> bool {
    pixel.0[..3]
        .iter()
        .zip(color)
        .all(|(&channel, wanted)| channel.abs_diff(wanted) <= 3)
}

/// The number of pixels of the colour in each row of the picture.
fn row_counts(picture: &image::RgbaImage, color: [u8; 3]) -> Vec<usize> {
    picture
        .rows()
        .map(|row| row.filter(|pixel| is_near(pixel, color)).count())
        .collect()
}

#[test]
fn a_hud_from_a_script_shows_its_text_and_bars_at_the_scale_of_the_size_option() {
    // The bar is 400 UI units wide and half full.
    for (size, scale) in [
        ("1280x720", 0.75),
        ("1920x1080", 1.0),
        ("2560x1440", 2560.0 / 1920.0),
    ] {
        let (output, path) =
            run_screenshot_with("ui_hud", &format!("ui_hud_{size}"), &["--size", size]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "{size}, stderr: {stderr}");
        let picture = image::open(&path).expect("a PNG picture").to_rgba8();

        let oil = row_counts(&picture, OIL);
        let filled = *oil.iter().max().unwrap();
        let expected = 200.0 * scale;
        assert!(
            (filled as f32 - expected).abs() <= 2.0,
            "{size}: the filled part is {filled} pixels and not {expected}"
        );

        let bar_top = oil.iter().position(|&count| count == filled).unwrap();
        let text: usize = row_counts(&picture, TEXT)[..bar_top].iter().sum();
        assert!(text > 100, "{size}: no text above the bar");
    }
}

/// Each value flag also takes its value after `=`, such as `--frames=3`.
#[test]
fn a_value_after_an_equals_sign_sets_the_flag() {
    let picture = Path::new(env!("CARGO_TARGET_TMPDIR")).join("equals_form.png");
    let project = fresh_copy("screenshot_frame_count", "screenshot_equals_form");
    let run = |options: &[&str]| {
        let _ = std::fs::remove_file(&picture);
        Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("run")
            .arg(&project)
            // The two-word form, so that a phi that ignores `=` opens no window.
            .arg("--screenshot")
            .arg(&picture)
            .args(options)
            .output()
            .expect("the phi binary runs")
    };
    // The script fails in its eighth update, so a run of 20 frames fails and 3 frames do not.
    let output = run(&["--frames", "20"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let output = run(&["--frames=3", "--size=96x48", "--render-level=basic"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert_eq!(png_size(&picture), (96, 48));
    // A run prints no level, so a level that does not exist shows that phi reads the value.
    let output = run(&["--frames=3", "--render-level=fastest"]);
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "render level must be auto, full, standard or basic\n"
    );
    assert_eq!(output.status.code(), Some(1));
}
