//! Tests that the scripts get the button facts of the phase that they run in. `onFixedUpdate`
//! sees each press and release once, also when a frame has two fixed steps or none.

use std::path::Path;

use phi_core::{App, Entity, Transform2D};
use phi_input::{InputPlugin, InputState, KeyCode};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FIXED_DT: f32 = 1.0 / 60.0;

/// What `ButtonCounter` saw.
#[derive(Debug, PartialEq)]
struct Seen {
    frame_presses: f32,
    step_presses: f32,
    step_releases: f32,
    steps_with_space_down: f32,
}

fn start() -> (App, Entity) {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/button_counter/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "ButtonCounter".to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    tick(&mut app, FIXED_DT);
    tick(&mut app, FIXED_DT);
    (app, entity)
}

/// Runs one frame of `dt` seconds and fails on a script error.
fn tick(app: &mut App, dt: f32) {
    app.tick(dt);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

fn input(app: &mut App) -> &mut InputState {
    app.world.get_resource_mut::<InputState>().unwrap()
}

fn seen(app: &App, entity: Entity) -> Seen {
    let transform = app.world.get_component::<Transform2D>(entity).unwrap();
    Seen {
        frame_presses: transform.position.x,
        step_presses: transform.position.y,
        step_releases: transform.z,
        steps_with_space_down: transform.rotation,
    }
}

#[test]
fn on_fixed_update_sees_a_press_and_a_release_once_in_a_frame_with_two_fixed_steps() {
    let (mut app, entity) = start();

    input(&mut app).set_synthetic_action("jump", true);
    tick(&mut app, 2.0 * FIXED_DT);
    input(&mut app).set_synthetic_action("jump", false);
    tick(&mut app, 2.0 * FIXED_DT);

    assert_eq!(
        seen(&app, entity),
        Seen {
            frame_presses: 1.0,
            step_presses: 1.0,
            step_releases: 1.0,
            steps_with_space_down: 0.0,
        }
    );
}

#[test]
fn on_fixed_update_sees_the_press_of_a_frame_with_no_fixed_step() {
    let (mut app, entity) = start();

    input(&mut app).set_synthetic_action("jump", true);
    tick(&mut app, FIXED_DT / 2.0);
    tick(&mut app, FIXED_DT / 2.0);

    assert_eq!(
        seen(&app, entity),
        Seen {
            frame_presses: 1.0,
            step_presses: 1.0,
            step_releases: 0.0,
            steps_with_space_down: 0.0,
        }
    );
}

#[test]
fn on_fixed_update_sees_a_key_tap_of_a_frame_with_no_fixed_step() {
    let (mut app, entity) = start();

    input(&mut app).set_key(KeyCode::Space, true);
    tick(&mut app, FIXED_DT / 2.0);
    input(&mut app).set_key(KeyCode::Space, false);
    tick(&mut app, FIXED_DT / 2.0);

    assert_eq!(seen(&app, entity).steps_with_space_down, 1.0);
}
