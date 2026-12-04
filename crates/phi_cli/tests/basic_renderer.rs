//! The Basic level can draw a 2D game without a GPU.

use std::{fs, path::Path, process::Command};

struct Screenshot {
    picture: image::RgbaImage,
    stderr: String,
}

impl Screenshot {
    fn gpu_reference(&self) -> Option<&image::RgbaImage> {
        if self
            .stderr
            .contains("GPU unavailable; using Basic for the capture")
        {
            return None;
        }
        assert!(
            self.stderr
                .contains("Initialized Phi headless wgpu renderer"),
            "the screenshot did not report the renderer: {}",
            self.stderr
        );
        Some(&self.picture)
    }
}

fn screenshot(project: &Path, path: &Path, level: &str, backend: Option<&str>) -> Screenshot {
    let mut command = Command::new(env!("CARGO_BIN_EXE_phi"));
    if let Some(backend) = backend {
        command.env("WGPU_BACKEND", backend);
    }
    let output = command
        .env(
            "RUST_LOG",
            "phi_render_wgpu::gpu=info,phi_engine::runner=warn",
        )
        .arg("run")
        .arg(project)
        .args(["--render-level", level, "--screenshot"])
        .arg(path)
        .args(["--frames", "60", "--size", "320x180"])
        .output()
        .expect("phi runs");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "{level} screenshot failed: {stderr}"
    );
    Screenshot {
        picture: image::open(path).expect("a PNG screenshot").to_rgba8(),
        stderr,
    }
}

#[test]
fn basic_draws_neon_survivors_close_to_the_gpu_picture() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repository.join("examples/neon_survivors");
    let folder = std::env::temp_dir().join(format!("phi-basic-screenshot-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("screenshot folder");
    let basic = screenshot(&project, &folder.join("basic.png"), "basic", None).picture;
    let full = screenshot(&project, &folder.join("full.png"), "full", None);
    assert_eq!(basic.dimensions(), full.picture.dimensions());
    assert_eq!(basic.dimensions(), (320, 180));
    assert!(
        basic
            .pixels()
            .any(|pixel| pixel[0] > 180 && pixel[1] > 180 && pixel[2] > 180),
        "the CPU draws the glowing game shapes"
    );
    if let Some(reference) = full.gpu_reference() {
        let difference: f64 = basic
            .pixels()
            .zip(reference.pixels())
            .flat_map(|(a, b)| (0..3).map(move |channel| a[channel].abs_diff(b[channel]) as f64))
            .sum::<f64>()
            / (320.0 * 180.0 * 3.0);
        assert!(
            difference < 32.0,
            "mean RGB difference {difference} exceeds the tolerance for the half-size CPU picture"
        );
    } else {
        eprintln!("Skipped GPU picture comparison because no native GPU backend was available");
    }
    fs::remove_dir_all(folder).expect("remove screenshots");
}

#[test]
fn no_native_gpu_backend_uses_the_basic_picture() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repository.join("templates/2d");
    let folder = std::env::temp_dir().join(format!("phi-basic-fallback-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("screenshot folder");
    let basic = screenshot(&project, &folder.join("basic.png"), "basic", None);
    // The browser backend cannot be selected by the native window or headless renderer.
    let fallback = screenshot(
        &project,
        &folder.join("fallback.png"),
        "auto",
        Some("webgpu"),
    );
    assert_eq!(
        basic.picture, fallback.picture,
        "automatic fallback draws the same Basic frame"
    );
    assert!(
        fallback.gpu_reference().is_none(),
        "a Basic fallback cannot be used as the GPU reference: {}",
        fallback.stderr
    );
    fs::remove_dir_all(folder).expect("remove screenshots");
}
