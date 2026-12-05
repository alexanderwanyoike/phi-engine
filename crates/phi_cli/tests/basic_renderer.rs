//! The Basic level can draw a 2D game without a GPU.

use std::{
    fs,
    io::Write,
    path::Path,
    process::{self, Command, Stdio},
};

use phi_engine::render::RenderLevel;
use serde_json::{json, Value};

struct Screenshot {
    picture: image::RgbaImage,
    level: RenderLevel,
}

fn call(id: u32, name: &str, arguments: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })
}

fn call_result(response: &str, id: u32) -> Value {
    let message: Value = serde_json::from_str(response).expect("MCP JSON response");
    assert_eq!(message["id"], id);
    let result = &message["result"];
    let payload = result["content"][0]["text"]
        .as_str()
        .expect("MCP tool result text");
    assert_eq!(result["isError"], false, "MCP tool {id} failed: {payload}");
    serde_json::from_str(payload).expect("tool result JSON")
}

fn screenshot(project: &Path, name: &str, level: &str, backend: Option<&str>) -> Screenshot {
    let mut command = Command::new(env!("CARGO_BIN_EXE_phi"));
    if let Some(backend) = backend {
        command.env("WGPU_BACKEND", backend);
    }
    let mut child = command
        .env("RUST_LOG", "off")
        .arg("run")
        .arg(project)
        .args(["--render-level", level, "--mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("phi runs");
    {
        let mut input = child.stdin.take().expect("MCP request pipe");
        let file_name = format!("render-check-{}-{name}.png", process::id());
        let requests = [
            call(1, "playtest_step_frames", json!({ "count": 60 })),
            call(
                2,
                "render_capture_viewport",
                json!({ "file_name": file_name }),
            ),
            call(3, "render_level", json!({})),
        ];
        for request in requests {
            writeln!(input, "{request}").expect("send MCP tool call");
        }
    }
    let output = child.wait_with_output().expect("MCP exits at end of input");
    assert!(
        output.status.success(),
        "{level} screenshot failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("MCP stdout is UTF-8");
    let mut lines = stdout.lines();
    call_result(lines.next().expect("step reply"), 1);
    let capture = call_result(lines.next().expect("capture reply"), 2);
    let renderer = call_result(lines.next().expect("renderer reply"), 3);
    assert!(lines.next().is_none(), "unexpected MCP response: {stdout}");
    let path = capture["saved_path"].as_str().expect("saved capture path");
    let picture = image::open(path).expect("a PNG screenshot").to_rgba8();
    fs::remove_file(path).expect("remove screenshot");
    let level = serde_json::from_value(renderer["level"].clone()).expect("typed render level");
    Screenshot { picture, level }
}

const MAX_NEON_MEAN_ERROR: f64 = 12.0;

fn is_neon(pixel: &image::Rgba<u8>) -> bool {
    let [r, g, b, _] = pixel.0;
    let peak = r.max(g).max(b);
    peak >= 150 && peak - r.min(g).min(b) >= 45
}

fn mean_rgb_difference(basic: &image::RgbaImage, full: &image::RgbaImage) -> Option<f64> {
    let mut channel_errors = 0.0;
    let mut pixels = 0;
    for (a, b) in basic.pixels().zip(full.pixels()) {
        if is_neon(a) || is_neon(b) {
            for channel in 0..3 {
                channel_errors += f64::from(a[channel].abs_diff(b[channel]));
            }
            pixels += 1;
        }
    }
    (pixels != 0).then(|| channel_errors / (f64::from(pixels) * 3.0))
}

#[test]
fn basic_draws_neon_survivors_close_to_the_gpu_picture() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repository.join("examples/neon_survivors");
    let basic = screenshot(&project, "neon-basic", "basic", None);
    let full = screenshot(&project, "neon-gpu", "full", None);
    assert_eq!(basic.level, RenderLevel::Basic);
    assert_eq!(basic.picture.dimensions(), full.picture.dimensions());
    assert_eq!(basic.picture.dimensions(), (1280, 720));
    assert!(
        basic.picture.pixels().any(is_neon),
        "the CPU draws the glowing game shapes"
    );
    if full.level != RenderLevel::Full {
        eprintln!(
            "Skipped the Full picture comparison. The active level was {:?}",
            full.level
        );
        return;
    }
    let difference = mean_rgb_difference(&basic.picture, &full.picture)
        .expect("the renderers drew pixels to compare");
    assert!(
        difference < MAX_NEON_MEAN_ERROR,
        "mean RGB difference on neon shapes is {difference:.2}; limit {MAX_NEON_MEAN_ERROR}"
    );
}

#[test]
fn no_native_gpu_backend_uses_the_basic_picture() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = repository.join("templates/2d");
    let basic = screenshot(&project, "forced", "basic", None);
    // The browser backend cannot be selected by the native window or headless renderer.
    let fallback = screenshot(&project, "fallback", "auto", Some("webgpu"));
    assert_eq!(basic.level, RenderLevel::Basic);
    assert_eq!(fallback.level, RenderLevel::Basic);
    assert!(
        basic.picture == fallback.picture,
        "automatic fallback draws the same Basic frame"
    );
}

#[test]
fn a_dark_background_cannot_hide_a_missing_neon_shape() {
    let dark = image::Rgba([0, 0, 0, 255]);
    let basic = image::RgbaImage::from_pixel(128, 128, dark);
    let mut full = basic.clone();
    for x in 61..67 {
        for y in 61..67 {
            full.put_pixel(x, y, image::Rgba([0, 255, 255, 255]));
        }
    }
    let difference = mean_rgb_difference(&basic, &full).expect("the reference has a neon shape");
    assert!(
        difference > MAX_NEON_MEAN_ERROR,
        "the missing shape was hidden by a mean error of {difference}"
    );
}
