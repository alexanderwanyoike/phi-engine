//! Compare the Standard and Full pictures of the same game frame.

use std::path::Path;

use phi_engine::render::{with_frame, FrameDesc, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

#[test]
fn lampwarden_looks_close_on_standard_and_full() {
    let width = 640;
    let height = 400;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
    let mut project = LoadedProject::load(folder).expect("Lampwarden loads");
    project.manifest.project.entry_scene = "scenes/main.scene.json".to_owned();
    let mut app = project.build_app(true).expect("the app builds");
    app.world
        .resource_or_default::<UiViewport>()
        .resize(width, height, 1.0);
    app.startup();
    app.step_frames(120, 1.0 / 60.0);
    let scripts = app
        .world
        .get_resource::<ScriptRuntime>()
        .expect("the game scripts");
    assert!(
        scripts.first_error().is_none(),
        "game script error: {:?}",
        scripts.first_error()
    );
    let frame = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the game frame");
    assert!(!frame.meshes.is_empty(), "the game frame has meshes");
    let mut render = |level| {
        let mut renderer = HeadlessRenderer::new_with_level(width, height, Some(level))
            .expect("headless renderer");
        assert_eq!(renderer.caps().level, level);
        with_frame(&mut app.world, |frame, fonts| {
            renderer.render_to_rgba8(frame, fonts)
        })
        .expect("the game picture")
    };
    let full = render(RenderLevel::Full);
    let standard = render(RenderLevel::Standard);
    let total_difference: u64 = full
        .as_chunks::<4>()
        .0
        .iter()
        .zip(standard.as_chunks::<4>().0.iter())
        .flat_map(|(a, b)| a[..3].iter().zip(&b[..3]))
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let mean_difference = total_difference as f64 / f64::from(width * height * 3);
    assert!(
        mean_difference < 4.0,
        "mean RGB difference: {mean_difference:.2} of 255"
    );
}
