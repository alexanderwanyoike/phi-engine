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

#[path = "../../phi_render_wgpu/tests/support/image_comparison.rs"]
mod image_comparison;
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
            fs::create_dir_all(&folder).unwrap();
            actual.save(Path::new(&folder).join(&file)).unwrap();
        }
        let path = fixture().join("captures").join(&file);
        match image::open(&path) {
            Ok(capture) => image_comparison::compare_images(
                &file,
                &actual,
                &capture.into_rgba8(),
                &mut failures,
            ),
            Err(error) => failures.push(format!("{}: {error}", path.display())),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
