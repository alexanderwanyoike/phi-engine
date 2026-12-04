//! The Basic level can draw a 2D game without a GPU.

use std::{fs, path::Path, process::Command};

fn screenshot(project: &Path, path: &Path, level: &str) -> image::RgbaImage {
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("run")
        .arg(project)
        .args(["--render-level", level, "--screenshot"])
        .arg(path)
        .args(["--frames", "60", "--size", "320x180"])
        .output()
        .expect("phi runs");
    assert!(
        output.status.success(),
        "{level} screenshot failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    image::open(path).expect("a PNG screenshot").to_rgba8()
}

#[test]
fn basic_draws_neon_survivors_close_to_the_gpu_picture() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repository.join("examples/neon_survivors");
    let folder = std::env::temp_dir().join(format!("phi-basic-screenshot-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("screenshot folder");
    let basic = screenshot(&project, &folder.join("basic.png"), "basic");
    let full = screenshot(&project, &folder.join("full.png"), "full");
    assert_eq!(basic.dimensions(), full.dimensions());
    assert_eq!(basic.dimensions(), (320, 180));
    assert!(
        basic
            .pixels()
            .any(|pixel| pixel[0] > 180 && pixel[1] > 180 && pixel[2] > 180),
        "the CPU draws the glowing game shapes"
    );
    let difference: f64 = basic
        .pixels()
        .zip(full.pixels())
        .flat_map(|(a, b)| (0..3).map(move |channel| a[channel].abs_diff(b[channel]) as f64))
        .sum::<f64>()
        / (320.0 * 180.0 * 3.0);
    assert!(
        difference < 32.0,
        "mean RGB difference {difference} exceeds the tolerance for the half-size CPU picture"
    );
    fs::remove_dir_all(folder).expect("remove screenshots");
}

#[test]
fn no_native_gpu_backend_uses_the_basic_picture() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repository.join("templates/2d");
    let folder = std::env::temp_dir().join(format!("phi-basic-fallback-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("screenshot folder");
    let basic = screenshot(&project, &folder.join("basic.png"), "basic");
    let fallback_path = folder.join("fallback.png");
    // The browser backend cannot be selected by the native window or headless renderer.
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .env("WGPU_BACKEND", "webgpu")
        .arg("run")
        .arg(&project)
        .args(["--render-level", "auto", "--screenshot"])
        .arg(&fallback_path)
        .args(["--frames", "60", "--size", "320x180"])
        .output()
        .expect("phi runs");
    assert!(
        output.status.success(),
        "fallback screenshot failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let fallback = image::open(fallback_path).expect("fallback PNG").to_rgba8();
    assert_eq!(
        basic, fallback,
        "automatic fallback draws the same Basic frame"
    );
    fs::remove_dir_all(folder).expect("remove screenshots");
}
