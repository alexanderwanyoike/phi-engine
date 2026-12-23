//! The pipelines must be ready before a loaded game draws its first frame.

use std::path::Path;

use phi_engine::render::{with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_input::GamepadBackend;
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

// One test for each level, so that a test runner can run the two levels at the same time.
#[test]
fn lampwarden_makes_no_full_pipelines_in_sixty_seconds_of_play() {
    check_lampwarden_warmup(RenderLevel::Full);
}

#[test]
fn lampwarden_makes_no_standard_pipelines_in_sixty_seconds_of_play() {
    check_lampwarden_warmup(RenderLevel::Standard);
}

fn check_lampwarden_warmup(level: RenderLevel) {
    let width = 160;
    let height = 100;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
    let mut project = LoadedProject::load(folder).expect("Lampwarden loads");
    project.manifest.project.entry_scene = "scenes/main.scn".to_owned();
    let mut app = project.build_app(true).expect("the game scene loads");
    app.world.remove_resource::<GamepadBackend>();
    app.world
        .resource_or_default::<UiViewport>()
        .resize(width, height, 1.0);
    app.startup();

    let mut renderer =
        HeadlessRenderer::new_with_level(width, height, Some(level)).expect("headless renderer");
    assert_eq!(renderer.caps().level, level);

    let mut saw_text = false;
    for tick in 0..60 * 60 {
        app.tick(1.0 / 60.0);
        with_frame(&mut app.world, |frame, fonts| {
            saw_text |= frame
                .ui
                .draw_list
                .layers
                .iter()
                .any(|layer| !layer.texts.is_empty());
            renderer
                .render_to_rgba8(frame, fonts)
                .expect("draw the running game");
        });
        assert_eq!(
            renderer.ui_status().text_error(),
            None,
            "could not draw {level:?} text during frame {tick}"
        );
        assert_eq!(
            renderer.frame_stats().pipelines_made_during_play,
            0,
            "created a {level:?} pipeline during frame {tick}"
        );
    }
    assert!(saw_text, "the game drew interface text");
    let scripts = app
        .world
        .get_resource::<ScriptRuntime>()
        .expect("the game scripts");
    assert!(
        scripts.first_error().is_none(),
        "game script error: {:?}",
        scripts.first_error()
    );
}
