use std::path::Path;

use phi_core::{App, Transform2D};
use phi_input::{Cursor, CursorMode, CursorState, InputPlugin};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn scripts_set_cursor_modes_and_read_the_state_on_the_next_step() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cursor/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "CursorProbe".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );

    for (step, (mode, state)) in [
        (CursorMode::Locked, CursorState::Locked),
        (CursorMode::Locked, CursorState::Locked),
        (CursorMode::Hidden, CursorState::Hidden),
        (CursorMode::Free, CursorState::Free),
        (CursorMode::Free, CursorState::Free),
    ]
    .into_iter()
    .enumerate()
    {
        if step == 1 {
            app.world
                .get_resource_mut::<Cursor>()
                .unwrap()
                .set_menu_open(true);
        }
        app.tick(1.0 / 60.0);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
        let cursor = app.world.get_resource::<Cursor>().unwrap();
        assert_eq!(cursor.mode(), mode);
        assert_eq!(cursor.state(), state);
        assert_eq!(
            app.world
                .get_component::<Transform2D>(entity)
                .unwrap()
                .position
                .x,
            (step + 1) as f32
        );
    }
}

#[test]
fn a_script_sees_pending_until_the_window_confirms_a_lock() {
    let entry =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pending_cursor/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
    cursor.use_window_host();
    cursor.set_mode(CursorMode::Locked, true);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "PendingProbe".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );

    app.tick(1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position
            .x,
        1.0
    );

    let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
    assert!(cursor.take_lock_request());
    cursor.lock_started();
    app.tick(1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position
            .x,
        2.0
    );
}
