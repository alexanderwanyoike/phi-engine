//! The project fonts fixture of the browser tests draws two project fonts with token and number
//! sizes, outlines and a bloom layer. Each render level must match its checked-in capture, which
//! the Chrome tests also compare with.
//!
//! To write the captures again, run this test with `PHI_SCREENSHOT_DIR` set, check the pictures
//! in that folder, and copy them to `tests/web/fixtures/fonts/captures`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use image::RgbaImage;
use phi_engine::core::App;
use phi_engine::render::RenderLevel;
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use phi_ui::UiViewport;

mod level_render;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;
const SCENE: &str = "scenes/main.scn";
/// The project path of each font and its test font in phi_ui, as `scripts/build-fonts-test.sh`
/// copies them, so the repository keeps one copy of each font file.
const FONTS: [(&str, &str); 2] = [
    ("fonts/Bangers-Regular.ttf", "Bangers-Regular.ttf"),
    ("fonts/Exo2-Regular.ttf", "Exo2-Variable.ttf"),
];
/// The limits of the screenshot tests of phi_render_wgpu, which allow the rounding of other GPUs.
const MEAN_RGB_LIMIT: f64 = 1.0;
const LARGE_CHANNEL_DELTA: u8 = 16;
const CHANGED_PIXEL_FRACTION_LIMIT: f64 = 0.01;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/fonts")
}

/// Starts the fixture and steps it two times, as the web build script and the Chrome tests do.
fn start() -> App {
    let folder = fixture();
    let fonts = FONTS
        .iter()
        .map(|(path, file)| {
            let bytes = fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../phi_ui/tests/fonts")
                    .join(file),
            )
            .unwrap();
            ((*path).to_owned(), bytes)
        })
        .collect();
    let project = LoadedProject::from_sources(
        &fs::read_to_string(folder.join("phi.toml")).unwrap(),
        BTreeMap::from([(
            SCENE.to_owned(),
            fs::read_to_string(folder.join(SCENE)).unwrap(),
        )]),
        BTreeMap::new(),
        fonts,
        ScriptSource::Watched(folder.join("scripts/index.ts")),
    )
    .unwrap();
    let mut app = project.build_app(true).unwrap();
    app.world
        .resource_or_default::<UiViewport>()
        .resize(WIDTH, HEIGHT, 1.0);
    app.startup();
    app.step_frames(2, 1.0 / 60.0);
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None);
    app
}

/// The difference from the capture, or `None` when it is in the limits.
fn difference(actual: &RgbaImage, capture: &RgbaImage) -> Option<String> {
    if actual.dimensions() != capture.dimensions() {
        return Some(format!("the capture is {:?}", capture.dimensions()));
    }
    let mut rgb_delta = 0u64;
    let mut changed_pixels = 0u64;
    for (actual, capture) in actual.pixels().zip(capture.pixels()) {
        let delta = [0, 1, 2].map(|channel| actual[channel].abs_diff(capture[channel]));
        rgb_delta += delta.into_iter().map(u64::from).sum::<u64>();
        if delta.into_iter().any(|value| value > LARGE_CHANNEL_DELTA) {
            changed_pixels += 1;
        }
    }
    let pixel_count = f64::from(WIDTH * HEIGHT);
    let mean_delta = rgb_delta as f64 / (pixel_count * 3.0);
    let changed_fraction = changed_pixels as f64 / pixel_count;
    (mean_delta > MEAN_RGB_LIMIT || changed_fraction > CHANGED_PIXEL_FRACTION_LIMIT).then(|| {
        format!(
            "mean RGB delta {mean_delta:.2} (limit {MEAN_RGB_LIMIT:.2}); pixels with a channel delta above {LARGE_CHANNEL_DELTA}: {:.2}% (limit {:.2}%)",
            changed_fraction * 100.0,
            CHANGED_PIXEL_FRACTION_LIMIT * 100.0,
        )
    })
}

#[test]
fn each_level_draws_the_project_fonts_of_its_capture() {
    let mut app = start();
    let mut failures = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic] {
        let file = format!("{level:?}.png").to_lowercase();
        let actual = RgbaImage::from_raw(
            WIDTH,
            HEIGHT,
            level_render::render(&mut app, level, WIDTH, HEIGHT),
        )
        .unwrap();
        if let Ok(folder) = std::env::var("PHI_SCREENSHOT_DIR") {
            actual.save(Path::new(&folder).join(&file)).unwrap();
        }
        let path = fixture().join("captures").join(&file);
        match image::open(&path) {
            Ok(capture) => failures.extend(
                difference(&actual, &capture.into_rgba8()).map(|error| format!("{file}: {error}")),
            ),
            Err(error) => failures.push(format!("{}: {error}", path.display())),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
