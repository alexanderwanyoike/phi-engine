//! Compare the Standard and Full pictures of the same game frame.

use std::path::Path;

use phi_engine::render::{FrameDesc, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;

#[test]
fn lampwarden_looks_close_on_standard_and_full() {
    let width = 320;
    let height = 200;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
    let mut project = LoadedProject::load(folder).expect("Lampwarden loads");
    project.manifest.project.entry_scene = "scenes/main.scene.json".to_owned();
    let mut app = project.build_app(true).expect("the app builds");
    app.startup();
    app.step_frames(2, 1.0 / 60.0);
    let frame = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the game frame");
    let render = |level| {
        let mut renderer = HeadlessRenderer::new_with_level(width, height, Some(level))
            .expect("headless renderer");
        assert_eq!(renderer.caps().level, level);
        renderer
            .render_to_rgba8(frame, None)
            .expect("the game picture")
    };
    let full = render(RenderLevel::Full);
    let standard = render(RenderLevel::Standard);
    let total_difference: u64 = full
        .chunks_exact(4)
        .zip(standard.chunks_exact(4))
        .flat_map(|(a, b)| a[..3].iter().zip(&b[..3]))
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let mean_difference = total_difference as f64 / f64::from(width * height * 3);
    assert!(
        mean_difference < 12.0,
        "mean RGB difference: {mean_difference:.2} of 255"
    );
}
