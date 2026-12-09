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

#[test]
fn mouse_movement_accumulates_for_one_frame_and_clear_keeps_it() {
    let mut app = app();
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);

    let before = call(
        &mut rpc,
        &mut app,
        "playtest.input",
        json!({"mouse_delta":[8.5,-2.0]}),
    );
    assert_eq!(before["input"]["mouse_delta"], json!([0.0, 0.0]));
    call(
        &mut rpc,
        &mut app,
        "playtest.input",
        json!({"clear":true, "mouse_delta":[3.5,-1.0]}),
    );
    call(&mut rpc, &mut app, "playtest.step", json!({"count":1}));
    let result = call(&mut rpc, &mut app, "playtest.input", json!({}));
    assert_eq!(result["input"]["mouse_delta"], json!([12.0, -3.0]));
    assert_eq!(result["input"]["step_mouse_delta"], json!([12.0, -3.0]));

    call(&mut rpc, &mut app, "playtest.step", json!({"count":1}));
    let result = call(&mut rpc, &mut app, "playtest.input", json!({}));
    assert_eq!(result["input"]["mouse_delta"], json!([0.0, 0.0]));
    assert_eq!(result["input"]["step_mouse_delta"], json!([0.0, 0.0]));
}

#[test]
fn a_malformed_mouse_delta_is_rejected_before_other_input_changes() {
    let mut app = app();
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);
    for delta in [json!([1]), json!([1, "x"]), json!([1e100, 0]), json!(null)] {
        let result = rpc.dispatch(
            &mut app,
            "playtest.input",
            json!({"mouse_delta": delta,"actions":{"jump":true}}),
        );
        assert!(result.unwrap_err().contains("mouse_delta"));
    }
    call(&mut rpc, &mut app, "playtest.step", json!({"count":1}));
    assert_eq!(
        app.world.get_resource::<Seen>().unwrap(),
        &[(false, false, false)]
    );
}
