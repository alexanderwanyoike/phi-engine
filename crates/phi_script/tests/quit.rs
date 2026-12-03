//! Tests that a script can quit a game where the host can close it.

use std::path::Path;

use phi_core::{App, Entity, Transform2D};
use phi_input::{InputPlugin, InputState};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{QuitControl, ScriptPlugin, ScriptRuntime, ScriptSource};

const FRAME: f32 = 1.0 / 60.0;

fn start(quit: Option<QuitControl>) -> (App, Entity) {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/quit_action/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    if let Some(quit) = quit {
        app.world.insert_resource(quit);
    }
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "QuitOnLeave".to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    run(&mut app, 2);
    (app, entity)
}

fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.tick(FRAME);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
    }
}

fn leave(app: &mut App) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_synthetic_action("leave", held);
        run(app, 1);
    }
}

fn can_quit_in_script(app: &App, entity: Entity) -> f32 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x
}

fn quit_requested(app: &App) -> bool {
    app.world
        .get_resource::<QuitControl>()
        .is_some_and(QuitControl::is_requested)
}

#[test]
fn a_script_quits_a_game_where_the_host_can_close_it() {
    let (mut app, entity) = start(Some(QuitControl::allowed()));
    assert_eq!(can_quit_in_script(&app, entity), 1.0);
    assert!(!quit_requested(&app));

    leave(&mut app);
    assert!(quit_requested(&app));
}

#[test]
fn a_game_without_a_host_that_can_close_it_cannot_quit() {
    let (mut app, entity) = start(None);
    assert_eq!(can_quit_in_script(&app, entity), 0.0, "as on the web");

    leave(&mut app);
    assert!(!quit_requested(&app));
}
