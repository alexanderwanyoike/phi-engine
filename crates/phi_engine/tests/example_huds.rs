//! Runs the arcade examples without a window, and reads the HUD that their scripts make.

mod support;

use std::path::Path;

use phi_engine::LoadedProject;
use phi_script::ScriptRuntime;
use support::Screen;

/// Runs one second of the example, and reads its screen.
fn screen_after_one_second(example: &str) -> Screen {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(example);
    let mut app = LoadedProject::load(dir)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads");
    app.startup();
    app.step_frames(60, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    Screen::read(&app, None)
}

#[test]
fn the_neon_survivors_hud_shows_the_health_the_level_the_dash_and_the_score() {
    let screen = screen_after_one_second("neon_survivors");
    for part in ["HP 5/5", "Level 1", "Dash", "Score "] {
        assert!(screen.shows(part), "no {part:?} in {screen}");
    }
    assert_eq!(
        screen.bars.len(),
        3,
        "health, experience and dash: {screen}"
    );
    assert_eq!(screen.bars[0], 1.0, "full health: {screen}");
}

#[test]
fn the_crystal_runner_hud_shows_the_hull_the_boost_the_level_and_the_score() {
    let screen = screen_after_one_second("crystal_runner_3d");
    for part in ["Hull 4/4", "Boost", "Level 1", "Score 0"] {
        assert!(screen.shows(part), "no {part:?} in {screen}");
    }
    assert_eq!(screen.bars, [1.0, 1.0], "a full hull and boost: {screen}");
}
