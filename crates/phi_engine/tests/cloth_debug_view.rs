//! The debug view shows the edges of the tails of the cloth test model, with the pinned rows in
//! their own colour, also for a wrong `columns` that passes the checks.

#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::App;
use phi_engine::render::{with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_script::ScriptSource;
use phi_ui::UiViewport;
use serde_json::{json, Value};

const MODEL: &str = "assets/models/cloth.glb";
const DT: f32 = 1.0 / 60.0;
const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
/// The sRGB colours of the edges in the pinned rows and in the free rows.
const PINNED: [u8; 3] = [220, 240, 140];
const FREE: [u8; 3] = [140, 160, 80];

/// The test model with the tails as grids of `columns` and `pinned_rows`.
fn scene(columns: usize, pinned_rows: usize) -> Value {
    let tail = |name: &str, tail: char| {
        json!({
            "name": name,
            "bones": cloth_character::tail_bones(tail),
            "columns": columns,
            "pinned_rows": pinned_rows,
        })
    };
    let rig = json!({ "layers": ["cloth"], "mask": [], "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')] });
    json!({
        "version": 25,
        "camera3d": {
            "position": [1.0, 1.3, -1.4],
            "target": [0, 1.1, -0.15],
            "up": [0, 1, 0],
            "fov_y_degrees": 40,
            "near": 0.1,
            "far": 100
        },
        "entities": [{
            "name": "Body",
            "model": MODEL,
            "transform3d": { "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
            "physics_rig": rig
        }]
    })
}

fn build(columns: usize, pinned_rows: usize) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rig_character/scripts/index.ts");
    let reader = MemoryReader::default();
    reader
        .insert(MODEL, cloth_character::cloth_character())
        .unwrap();
    let scene = scene(columns, pinned_rows);
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Cloth debug view'\n[plugins]\ncloth = true\n\
         [physics]\nlayers = ['world', 'cloth']\ndebug_view = true\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap();
    app.world
        .resource_or_default::<UiViewport>()
        .resize(WIDTH, HEIGHT, 1.0);
    app
}

fn render(app: &mut App) -> Vec<u8> {
    with_frame(&mut app.world, |frame, fonts| {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full))
            .expect("headless renderer");
        renderer.render_to_rgba8(frame, fonts).expect("GPU picture")
    })
}

/// The pixels near the colour `rgb`.
fn pixels_of(picture: &[u8], rgb: [u8; 3]) -> usize {
    picture
        .chunks_exact(4)
        .filter(|pixel| pixel.iter().zip(rgb).all(|(a, b)| a.abs_diff(b) <= 12))
        .count()
}

/// The picture of the debug view after the tails hang for a moment.
fn picture(columns: usize, pinned_rows: usize, file: &str) -> Vec<u8> {
    let mut app = build(columns, pinned_rows);
    app.step_frames(30, DT);
    let picture = render(&mut app);
    if let Some(dir) = std::env::var_os("PHI_CLOTH_CAPTURE_DIR") {
        let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
        image.save(Path::new(&dir).join(file)).unwrap();
    }
    picture
}

#[test]
fn the_debug_view_shows_the_edges_of_both_tails_with_the_pinned_rows_in_their_own_colour() {
    let right = picture(
        cloth_character::TAIL_COLUMNS,
        3,
        "cloth-debug-columns-3.png",
    );
    let (pinned, free) = (pixels_of(&right, PINNED), pixels_of(&right, FREE));
    assert!(pinned > 20, "{pinned} pixels of the pinned rows");
    assert!(free > 5 * pinned, "{free} pixels of the free rows");

    // 93 bones in 31 columns are 3 rows, and the one pinned row is as wide as the whole piece.
    let wrong = picture(31, 1, "cloth-debug-columns-31.png");
    let (wrong_pinned, wrong_free) = (pixels_of(&wrong, PINNED), pixels_of(&wrong, FREE));
    assert!(
        wrong_pinned > 2 * pinned,
        "{wrong_pinned} pixels of the pinned row"
    );
    assert!(wrong_free > 0, "{wrong_free} pixels of the free rows");
}
