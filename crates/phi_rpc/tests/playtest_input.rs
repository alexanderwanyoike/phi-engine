//! Tests that the game reads the input of `playtest.input` as it reads the input of a device.

use std::path::Path;

use phi_core::{App, Stage};
use phi_input::{InputMap, InputPlugin, InputState};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

/// (pressed, just pressed, just released) of the `jump` action in each frame of the game.
type Seen = Vec<(bool, bool, bool)>;

fn app() -> App {
    let mut app = App::new();
    app.add_plugin(InputPlugin::with_map(InputMap::default()))
        .insert_resource(Seen::new())
        .add_system(Stage::Update, |world| {
            let input = world.get_resource::<InputState>().unwrap();
            let seen = (
                input.is_action_pressed("jump"),
                input.is_action_just_pressed("jump"),
                input.is_action_just_released("jump"),
            );
            world.get_resource_mut::<Seen>().unwrap().push(seen);
        });
    app
}

fn call(dispatcher: &mut RpcDispatcher, app: &mut App, method: &str, params: Value) -> Value {
    dispatcher.dispatch(app, method, params).unwrap()
}

#[test]
fn the_result_gives_the_button_facts_of_the_last_frame() {
    let mut app = app();
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);

    call(
        &mut rpc,
        &mut app,
        "playtest.input",
        json!({ "actions": { "jump": true } }),
    );
    call(&mut rpc, &mut app, "playtest.step", json!({ "count": 2 }));
    let result = call(&mut rpc, &mut app, "playtest.input", json!({}));

    assert_eq!(result["input"]["step"], json!(2));
    assert_eq!(
        result["input"]["actions"],
        json!({
            "jump": {
                "down": true,
                "pressed": false,
                "released": false,
                "pressed_step": 1,
                "released_step": null,
            }
        })
    );
}

#[test]
fn an_injected_press_is_just_pressed_in_the_next_frame_and_just_released_after_the_release() {
    let mut app = app();
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);

    call(&mut rpc, &mut app, "playtest.step", json!({ "count": 1 }));
    call(
        &mut rpc,
        &mut app,
        "playtest.input",
        json!({ "actions": { "jump": true } }),
    );
    call(&mut rpc, &mut app, "playtest.step", json!({ "count": 2 }));
    call(
        &mut rpc,
        &mut app,
        "playtest.input",
        json!({ "actions": { "jump": false } }),
    );
    call(&mut rpc, &mut app, "playtest.step", json!({ "count": 2 }));

    assert_eq!(
        app.world.get_resource::<Seen>().unwrap(),
        &[
            (false, false, false),
            (true, true, false),
            (true, false, false),
            (false, false, true),
            (false, false, false),
        ]
    );
}
