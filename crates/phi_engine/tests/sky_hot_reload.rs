//! A saved sky material, sky shader or param image changes the running desktop game.

#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::App;
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::MaterialFile;
use serde_json::{json, Value};

const FRAME: f32 = 1.0 / 60.0;
const MATERIAL: &str = "assets/materials/test-sky.mat";
const SHADER: &str = "assets/shaders/test-sky.wesl";
const IMAGE: &str = "assets/images/sky.png";
const RED: &[u8] = include_bytes!("fixtures/asset_reload/red.png");
const BLUE: &[u8] = include_bytes!("fixtures/asset_reload/blue.png");
const SIZE: u32 = 32;

/// A test sky of the colour of its image times `gain`.
const IMAGE_SKY: &str = r#"
import phi::sky::SkyInput;

struct Params { gain: f32 }
@group(3) @binding(10) var<uniform> params: Params;
@group(3) @binding(11) var sky_map: texture_2d<f32>;
@group(3) @binding(15) var sky_sampler: sampler;

fn sky(input: SkyInput) -> vec3<f32> {
    return textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb * params.gain;
}
"#;

fn material(gain: f32) -> Value {
    json!({ "kind": "sky", "shader": SHADER, "params": { "skyMap": IMAGE, "gain": gain } })
}

/// A project with the image sky and a cube far below the default camera, so the 3D pass draws.
fn project() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    for folder in [
        "scenes",
        "assets/materials",
        "assets/shaders",
        "assets/images",
    ] {
        fs::create_dir_all(path.join(folder)).unwrap();
    }
    fs::write(
        path.join(MANIFEST_FILE),
        "[project]\nname = \"Sky reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"scripts/index.js\"\n",
    )
    .unwrap();
    let scene = json!({
        "version": 21,
        "environment": { "sky": { "material": MATERIAL } },
        "entities": [
            {
                "name": "Floor",
                "transform3d": {
                    "position": [0.0, -500.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]
                },
                "mesh3d": {
                    "shape": "cube", "material": MaterialFile::default(), "visible": true
                }
            }
        ]
    });
    fs::write(path.join("scenes/main.scn"), scene.to_string()).unwrap();
    fs::write(path.join(MATERIAL), material(1.0).to_string()).unwrap();
    fs::write(path.join(SHADER), IMAGE_SKY).unwrap();
    fs::write(path.join(IMAGE), RED).unwrap();
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    app.step_frames(1, FRAME);
    app
}

/// Saves `bytes` to `file` as an editor does: a new file that replaces the old one.
fn save(file: &Path, bytes: &[u8]) {
    let temporary = file.with_extension("new");
    fs::write(&temporary, bytes).unwrap();
    fs::rename(temporary, file).unwrap();
}

/// The colour of the centre pixel of the next frame.
fn centre(renderer: &mut HeadlessRenderer, app: &App) -> [u8; 3] {
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let pixels = renderer.render_to_rgba8(frame, None).unwrap();
    let offset = ((SIZE / 2 * SIZE + SIZE / 2) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

/// Steps the game and draws frames until the centre pixel passes `test`. The file watch sends
/// its events from another thread, so the test waits for 5 seconds at most.
fn wait_for_sky(
    app: &mut App,
    renderer: &mut HeadlessRenderer,
    description: &str,
    test: impl Fn([u8; 3]) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let colour = centre(renderer, app);
        if test(colour) {
            return;
        }
        assert!(Instant::now() < deadline, "{description}: {colour:?}");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn red([r, g, b]: [u8; 3]) -> bool {
    r > 120 && r > g.saturating_add(60) && r > b.saturating_add(60)
}

#[test]
fn a_saved_sky_material_shader_or_param_image_changes_the_running_game() {
    let project = project();
    let path = project.path();
    let mut app = start(path);
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    wait_for_sky(&mut app, &mut renderer, "the red sky did not show", red);

    save(&path.join(MATERIAL), material(0.0).to_string().as_bytes());
    wait_for_sky(
        &mut app,
        &mut renderer,
        "the saved gain did not show",
        |colour| colour.iter().all(|channel| *channel < 20),
    );

    save(&path.join(MATERIAL), material(1.0).to_string().as_bytes());
    wait_for_sky(&mut app, &mut renderer, "the gain of 1 did not show", red);
    save(&path.join(IMAGE), BLUE);
    wait_for_sky(
        &mut app,
        &mut renderer,
        "the saved image did not show",
        |[r, _, b]| b > r.saturating_add(60),
    );

    let green = IMAGE_SKY.replace(
        "textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb",
        "vec3<f32>(0.0, 1.0, 0.0)",
    );
    save(&path.join(SHADER), green.as_bytes());
    wait_for_sky(
        &mut app,
        &mut renderer,
        "the saved shader did not show",
        |[r, g, b]| g > r.saturating_add(60) && g > b.saturating_add(60),
    );
}
