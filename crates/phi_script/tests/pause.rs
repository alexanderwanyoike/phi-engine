//! Tests what the scripts do while the game is paused.

use std::path::Path;

use phi_core::{App, Entity, PauseReason, Time, Transform2D, Vec2};
use phi_input::{InputPlugin, InputState};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FRAME: f32 = 1.0 / 60.0;

fn start(fixture: &str) -> App {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    app
}

fn add(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

/// Runs the frames and fails on a script error.
fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.tick(FRAME);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
    }
}

fn set_paused(app: &mut App, paused: Option<PauseReason>) {
    app.world.get_resource_mut::<Time>().unwrap().paused = paused;
}

/// The update count in x and the fixed update count in y.
fn counts(app: &App, entity: Entity) -> Vec2 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
}

#[test]
fn a_paused_game_updates_only_the_components_that_run_when_paused() {
    let mut app = start("update_counter");
    let game = add(&mut app, "UpdateCounter");
    let menu = add(&mut app, "MenuCounter");
    run(&mut app, 3);
    let game_before = counts(&app, game);
    let menu_before = counts(&app, menu);
    assert!(game_before.x > 0.0 && game_before.y > 0.0);

    set_paused(&mut app, Some(PauseReason::Game));
    run(&mut app, 10);

    assert_eq!(counts(&app, game), game_before);
    assert_eq!(counts(&app, menu), menu_before + Vec2::new(10.0, 0.0));
}

/// Holds the action for one frame, and then releases it.
fn press(app: &mut App, action: &str) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_synthetic_action(action, held);
        run(app, 1);
    }
}

fn paused(app: &App) -> Option<PauseReason> {
    app.world.get_resource::<Time>().unwrap().paused
}

#[test]
fn a_script_pauses_and_resumes_the_game() {
    let mut app = start("pause_menu");
    let menu = add(&mut app, "PauseMenu");
    run(&mut app, 2);
    assert_eq!(paused(&app), None);
    assert_eq!(counts(&app, menu), Vec2::ZERO);

    press(&mut app, "pause");
    assert_eq!(paused(&app), Some(PauseReason::Game));
    assert_eq!(
        counts(&app, menu),
        Vec2::ONE,
        "the scripts see the pause and its reason"
    );

    press(&mut app, "resume");
    assert_eq!(paused(&app), None);
    assert_eq!(counts(&app, menu), Vec2::ZERO);
}

#[test]
fn a_script_cannot_resume_a_loading_pause() {
    let mut app = start("pause_menu");
    add(&mut app, "PauseMenu");
    run(&mut app, 2);
    set_paused(&mut app, Some(PauseReason::Loading));
    press(&mut app, "resume");
    assert_eq!(paused(&app), Some(PauseReason::Loading));
}
