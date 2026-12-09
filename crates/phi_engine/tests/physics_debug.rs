//! Collider overlays through the project loader and headless renderers.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::App;
use phi_engine::render::{with_current_frame, with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_scene::{load_scene_into_world, parse_scene_json};
use phi_script::ScriptSource;

const WIDTH: u32 = 192;
const HEIGHT: u32 = 144;
const SCENE: &str = r#"{
  "version": 5,
  "entities": [{
    "transform3d": {
      "position": [0, 1, 0],
      "rotation": [0, 0, 0, 1],
      "scale": [2, 2, 2]
    },
    "mesh3d": {
      "shape": "cube",
      "material": {
        "albedo": {"r": 0.25, "g": 0.36, "b": 0.43, "a": 1},
        "metallic": 0.15,
        "roughness": 0.5,
        "emissive": {"r": 0, "g": 0, "b": 0, "a": 1},
        "emissive_strength": 0
      },
      "visible": true
    },
    "collider3d": {}
  }]
}"#;

fn project(debug_view: bool) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Collider lines'\n[physics]\ndebug_view = {debug_view}\n"),
        BTreeMap::from([("scenes/main.scn".to_owned(), SCENE.to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .expect("the project accepts the debug-view setting")
    .build_app(true)
    .expect("the loaded scene has a static collider")
}

#[test]
fn collider_lines_change_a_full_headless_capture() {
    check_capture(RenderLevel::Full);
}

#[test]
fn collider_lines_change_a_standard_headless_capture() {
    check_capture(RenderLevel::Standard);
}

#[test]
fn a_capture_uses_the_new_scene_colliders_without_a_tick() {
    let mut app = project(true);
    app.tick(1.0 / 60.0);
    with_current_frame(&mut app.world, |frame, _| {
        assert!(!frame.debug_lines.lines_3d.is_empty());
    });

    let empty = parse_scene_json(br#"{"version":5,"entities":[]}"#).unwrap();
    load_scene_into_world(&mut app.world, &empty).unwrap();
    with_current_frame(&mut app.world, |frame, _| {
        assert!(frame.debug_lines.lines_3d.is_empty(), "old collider lines");
    });
}

fn check_capture(level: RenderLevel) {
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).expect("headless renderer");
    assert_eq!(renderer.caps().level, level);
    let mut without_lines = project(false);
    let mut with_lines = project(true);

    let plain = capture(&mut without_lines, &mut renderer);
    let marked = capture(&mut with_lines, &mut renderer);
    let changed = plain
        .as_chunks::<4>()
        .0
        .iter()
        .zip(marked.as_chunks::<4>().0)
        .filter(|(before, after)| before != after)
        .count();
    assert!(changed > 30, "{level:?} drew only {changed} line pixels");
    assert_eq!(capture(&mut with_lines, &mut renderer), marked);
    assert_eq!(
        renderer.frame_stats().pipelines_made_during_play,
        0,
        "{level:?} must create the line pipeline at warm-up"
    );
}

fn capture(app: &mut App, renderer: &mut HeadlessRenderer) -> Vec<u8> {
    app.tick(1.0 / 60.0);
    with_frame(&mut app.world, |frame, fonts| {
        renderer
            .render_to_rgba8(frame, fonts)
            .expect("headless capture")
    })
}
