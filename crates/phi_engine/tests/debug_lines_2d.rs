//! The debug view draws the 2D colliders, and the 3D colliders, in a headless capture on each
//! render level.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Color};
use phi_engine::render::{with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::render_cpu::CpuRenderer;
use phi_engine::LoadedProject;
use phi_script::ScriptSource;
use serde_json::{json, Value};

const WIDTH: u32 = 192;
const HEIGHT: u32 = 144;
/// The 2D camera shows 8 units of height, so a unit is 18 pixels.
const HALF_HEIGHT: f32 = 4.0;
const PIXELS_PER_UNIT: f32 = HEIGHT as f32 / (2.0 * HALF_HEIGHT);

/// A static 2D box from (0, 0) to (2, 2), with a sprite on it. The box is not at the centre of
/// the view, so a mirrored line misses its edges.
fn box_2d() -> Value {
    json!({
        "name": "Box",
        "transform2d": {"position": [1, 1], "rotation": 0, "scale": [1, 1], "z": 0},
        "sprite2d": {"color": {"r": 0.1, "g": 0.3, "b": 0.8, "a": 1}, "emissive": 1,
            "shape": "quad", "visible": true},
        "collider2d": {"shape": {"rectangle": {"half_extents": [1, 1]}}}
    })
}

/// A static 3D cube in front of the 3D camera, at the left of the picture.
fn cube_3d() -> Value {
    json!({
        "name": "Cube",
        "transform3d": {"position": [-2, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "collider3d": {}
    })
}

fn project(entities: Value, debug_view: bool) -> App {
    let scene = json!({
        "version": 19,
        "camera2d": {"position": [0, 0], "half_height": HALF_HEIGHT, "clear_color": Color::BLACK},
        "camera3d": {"position": [0, 0, 8], "target": [0, 0, 0], "up": [0, 1, 0],
            "fov_y_degrees": 50, "near": 0.1, "far": 100},
        "entities": entities
    });
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Collider lines 2D'\n[physics]\ndebug_view = {debug_view}\n"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

/// The capture and the colour of the first 2D line in 8-bit sRGB.
fn capture(app: &mut App, renderer: &mut Renderer) -> (Vec<u8>, Option<[u8; 3]>) {
    app.tick(1.0 / 60.0);
    with_frame(&mut app.world, |frame, fonts| {
        let colour = frame
            .debug_lines
            .lines_2d
            .first()
            .map(|line| srgb8(line.color));
        let pixels = match renderer {
            Renderer::Gpu(renderer) => renderer.render_to_rgba8(frame, fonts).unwrap(),
            Renderer::Basic(renderer) => {
                renderer.render(frame, fonts).unwrap();
                renderer.rgba().to_vec()
            }
        };
        (pixels, colour)
    })
}

fn srgb8(colour: Color) -> [u8; 3] {
    colour.to_rgb_array().map(|linear| {
        let srgb = if linear <= 0.003_130_8 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (srgb.clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

/// The pixel of the 2D world point (x, y).
fn pixel_of(x: f32, y: f32) -> (i32, i32) {
    let column = WIDTH as f32 / 2.0 + x * PIXELS_PER_UNIT;
    let row = HEIGHT as f32 / 2.0 - y * PIXELS_PER_UNIT;
    (column as i32, row as i32)
}

/// True when a pixel within 2 pixels of the point has the colour.
fn has_colour_near(pixels: &[u8], (column, row): (i32, i32), colour: [u8; 3]) -> bool {
    (-2..=2).any(|dy| {
        (-2..=2).any(|dx| {
            let index = 4 * ((row + dy) as usize * WIDTH as usize + (column + dx) as usize);
            pixels[index..index + 3]
                .iter()
                .zip(colour)
                .all(|(&got, wanted)| got.abs_diff(wanted) <= 8)
        })
    })
}

/// The number of pixels that the two captures do not share.
fn changed(before: &[u8], after: &[u8]) -> usize {
    let before = before.as_chunks::<4>().0;
    let after = after.as_chunks::<4>().0;
    before.iter().zip(after).filter(|(a, b)| a != b).count()
}

enum Renderer {
    Gpu(Box<HeadlessRenderer>),
    Basic(CpuRenderer),
}

fn renderer(level: RenderLevel) -> Renderer {
    if level == RenderLevel::Basic {
        return Renderer::Basic(CpuRenderer::new(WIDTH, HEIGHT).unwrap());
    }
    let renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    assert_eq!(renderer.caps().level, level);
    Renderer::Gpu(Box::new(renderer))
}

fn check_2d_box(level: RenderLevel) {
    let mut renderer = renderer(level);
    let (marked, colour) = capture(&mut project(json!([box_2d()]), true), &mut renderer);
    let colour = colour.expect("the debug view gives the lines of the 2D box");
    let (plain, _) = capture(&mut project(json!([box_2d()]), false), &mut renderer);

    for edge in [pixel_of(2.0, 1.0), pixel_of(1.0, 2.0)] {
        assert!(
            has_colour_near(&marked, edge, colour),
            "{level:?} has no line colour {colour:?} at the edge {edge:?}"
        );
        assert!(
            !has_colour_near(&plain, edge, colour),
            "{level:?} draws a line with the debug view off"
        );
    }
    for mirrored in [pixel_of(-2.0, 1.0), pixel_of(1.0, -2.0), pixel_of(1.0, 1.0)] {
        assert!(
            !has_colour_near(&marked, mirrored, colour),
            "{level:?} draws a line at {mirrored:?}, away from the edges"
        );
    }
}

fn check_both_dimensions(level: RenderLevel) {
    let mut renderer = renderer(level);
    let both = json!([box_2d(), cube_3d()]);
    let (plain, _) = capture(&mut project(both.clone(), false), &mut renderer);
    let (marked, colour) = capture(&mut project(both, true), &mut renderer);
    let (only_3d, _) = capture(&mut project(json!([cube_3d()]), true), &mut renderer);
    let colour = colour.expect("the debug view gives the lines of the 2D box");

    assert!(has_colour_near(&marked, pixel_of(2.0, 1.0), colour));
    assert!(
        changed(&plain, &only_3d) > 30,
        "{level:?} draws no 3D lines"
    );
    assert!(
        changed(&only_3d, &marked) > 30,
        "{level:?} draws no 2D lines beside the 3D lines"
    );
}

#[test]
fn full_draws_the_lines_of_a_2d_box_only_with_the_debug_view() {
    check_2d_box(RenderLevel::Full);
}

#[test]
fn standard_draws_the_lines_of_a_2d_box_only_with_the_debug_view() {
    check_2d_box(RenderLevel::Standard);
}

#[test]
fn full_draws_the_2d_and_the_3d_colliders_together() {
    check_both_dimensions(RenderLevel::Full);
}

#[test]
fn standard_draws_the_2d_and_the_3d_colliders_together() {
    check_both_dimensions(RenderLevel::Standard);
}

#[test]
fn basic_draws_the_lines_of_a_2d_box_only_with_the_debug_view() {
    check_2d_box(RenderLevel::Basic);
}

#[test]
fn basic_draws_the_2d_and_the_3d_colliders_together() {
    check_both_dimensions(RenderLevel::Basic);
}
