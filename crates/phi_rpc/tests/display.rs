//! The tools of an agent for the display, on the headless display. No test needs a window.

use phi_core::App;
use phi_render::{DisplayControl, DisplaySettings, FrameLimit, RenderPlugin, WindowMode};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

fn dispatcher() -> RpcDispatcher {
    // These tests save no capture.
    RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()))
}

#[test]
fn set_display_changes_the_display_settings_of_the_running_game() {
    let mut app = App::new();
    app.world.insert_resource(DisplayControl::default());

    let result = dispatcher()
        .dispatch(
            &mut app,
            "render.set_display",
            json!({ "vsync": false, "frame_limit": 120 }),
        )
        .unwrap();

    let settings = DisplaySettings {
        vsync: false,
        frame_limit: FrameLimit::try_from(120).unwrap(),
        ..DisplaySettings::default()
    };
    let display = app.world.get_resource::<DisplayControl>().unwrap();
    assert_eq!(display.current().settings, settings);
    // These two values can give no black screen, so they do not wait.
    assert_eq!(
        result,
        json!({
            "change": "none",
            "current": { "window_mode": "windowed", "vsync": false, "frame_limit": 120 }
        })
    );
}

/// A game with no window. The steps of the game advance the timer of a display change.
struct Game {
    app: App,
    rpc: RpcDispatcher,
}

impl Game {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugin(RenderPlugin);
        Self {
            app,
            rpc: dispatcher(),
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.rpc.dispatch(&mut self.app, method, params).unwrap()
    }

    fn step(&mut self, seconds: u32) {
        let count = seconds * 60;
        self.call("playtest.step", json!({ "count": count, "dt": 1.0 / 60.0 }));
    }

    fn display(&mut self) -> &DisplayControl {
        self.app.world.resource_or_default::<DisplayControl>()
    }
}

#[test]
fn a_window_mode_waits_and_goes_back_when_nobody_confirms() {
    let mut game = Game::new();

    let result = game.call("render.set_display", json!({ "window_mode": "borderless" }));

    assert_eq!(
        result,
        json!({
            "change": "waiting",
            "seconds_left": 15.0,
            "next": "Call render.confirm_display (in MCP render_confirm_display) to keep this \
                     change, or it goes back. To skip the wait, send the change again with \
                     keep: true.",
            "current": { "window_mode": "borderless", "vsync": true, "frame_limit": 0 }
        })
    );
    game.step(14);
    let window_mode = |game: &mut Game| game.display().current().settings.window_mode;
    assert_eq!(window_mode(&mut game), WindowMode::Borderless);
    game.step(2);
    assert_eq!(window_mode(&mut game), WindowMode::Windowed);
}

#[test]
fn set_display_refuses_a_window_mode_that_the_target_does_not_have() {
    let mut app = App::new();
    app.world
        .resource_or_default::<DisplayControl>()
        .remove_fullscreen();

    let error = dispatcher()
        .dispatch(
            &mut app,
            "render.set_display",
            json!({ "window_mode": "fullscreen" }),
        )
        .unwrap_err();

    assert!(error.contains("windowed, borderless"), "{error}");
}

#[test]
fn display_patch_rejects_null_fields_and_positional_parameters() {
    let mut app = App::new();
    let mut rpc = dispatcher();
    for patch in [json!({"vsync": null}), json!([true, 0, "windowed"])] {
        assert!(rpc.dispatch(&mut app, "render.set_display", patch).is_err());
    }
}

#[test]
fn set_display_refuses_an_unknown_setting() {
    let mut app = App::new();

    let error = dispatcher()
        .dispatch(&mut app, "render.set_display", json!({ "vsnyc": false }))
        .unwrap_err();

    assert!(error.contains("vsnyc"), "{error}");
}

/// The values of `current` that the agent changed.
fn changed(result: &Value) -> Value {
    let mut current = result["current"].clone();
    let values = current.as_object_mut().unwrap();
    values.remove("vsync");
    values.remove("frame_limit");
    current
}

#[test]
fn a_mode_a_size_and_a_monitor_wait_for_a_confirm() {
    let mode = json!({ "width": 1280, "height": 720, "refresh_rate": 60 });
    let size = json!({ "width": 800, "height": 600 });
    for (params, expected) in [
        (
            json!({ "mode": mode }),
            json!({ "window_mode": "fullscreen", "fullscreen_mode": mode }),
        ),
        (
            json!({ "size": size }),
            json!({ "window_mode": "windowed", "window_size": size }),
        ),
        (
            json!({ "monitor": "headless-2" }),
            json!({ "window_mode": "windowed", "monitor": "headless-2" }),
        ),
    ] {
        let mut game = Game::new();

        let result = game.call("render.set_display", params);
        assert_eq!(result["change"], "waiting", "{result}");
        assert_eq!(changed(&result), expected);

        game.step(16);
        let result = game.call("render.set_display", json!({}));
        assert_eq!(changed(&result), json!({ "window_mode": "windowed" }));
        assert_eq!(result["change"], "reverted");
        assert_eq!(result["reason"], "timeout");
        assert!(result.get("next").is_none(), "{result}");
    }
}

/// The text of the error of a display change, which must change no value.
fn refusal(params: Value) -> String {
    let mut game = Game::new();
    let error = game
        .rpc
        .dispatch(&mut game.app, "render.set_display", params)
        .expect_err("the change must give an error");
    assert_eq!(
        game.display().current().settings,
        DisplaySettings::default()
    );
    error
}

#[test]
fn a_mode_with_a_size_and_a_mode_that_is_not_there_are_errors() {
    let mode = json!({ "width": 1280, "height": 720, "refresh_rate": 60 });
    let size = json!({ "width": 800, "height": 600 });

    let error = refusal(json!({ "mode": mode, "size": size, "vsync": false }));
    assert!(
        error.contains("mode is for fullscreen and size is for a window"),
        "{error}"
    );

    let error = refusal(json!({ "mode": { "width": 1280, "height": 720, "refresh_rate": 75 } }));
    assert!(error.contains("1920 x 1080 at 144 Hz"), "{error}");
    let error = refusal(json!({ "mode": { "width": 1280, "height": 720 } }));
    assert!(error.contains("refresh_rate"), "{error}");
    let error = refusal(json!({ "monitor": "headless-3" }));
    assert!(error.contains("headless-1, headless-2"), "{error}");
}

#[test]
fn keep_makes_a_change_a_kept_value_at_once() {
    let mut game = Game::new();

    let result = game.call(
        "render.set_display",
        json!({ "window_mode": "borderless", "keep": true }),
    );

    assert_eq!(
        result,
        json!({
            "change": "kept",
            "current": { "window_mode": "borderless", "vsync": true, "frame_limit": 0 }
        })
    );
    game.step(16);
    let kept = game.display().kept().settings.window_mode;
    assert_eq!(kept, WindowMode::Borderless);
}

#[test]
fn the_same_change_again_with_keep_ends_the_wait() {
    let mut game = Game::new();
    game.call("render.set_display", json!({ "window_mode": "borderless" }));

    let params = json!({ "window_mode": "borderless", "keep": true });
    let result = game.call("render.set_display", params);

    assert_eq!(result["change"], "kept", "{result}");
    assert_eq!(changed(&result), json!({ "window_mode": "borderless" }));
}

#[test]
fn keep_during_a_wait_starts_from_the_kept_values() {
    let mut game = Game::new();
    let size = json!({ "width": 800, "height": 600 });
    game.call("render.set_display", json!({ "size": size }));

    let result = game.call(
        "render.set_display",
        json!({ "monitor": "headless-2", "keep": true }),
    );

    // Nobody confirmed the size, so it goes away.
    assert_eq!(result["change"], "kept");
    assert_eq!(
        changed(&result),
        json!({ "window_mode": "windowed", "monitor": "headless-2" })
    );
}

#[test]
fn an_agent_can_change_the_time_of_the_wait() {
    let mut game = Game::new();
    let params = json!({ "window_mode": "borderless", "confirm_seconds": 5 });
    let result = game.call("render.set_display", params);
    assert_eq!(result["seconds_left"], 5.0);
    // With keep: false, the change waits as with no keep.
    let params = json!({ "window_mode": "borderless", "confirm_seconds": 60, "keep": false });
    let result = game.call("render.set_display", params);
    assert_eq!(result["seconds_left"], 60.0);

    for seconds in [4, 61] {
        let error = refusal(json!({ "window_mode": "borderless", "confirm_seconds": seconds }));
        assert!(error.contains("between 5.0 and 60.0"), "{error}");
    }
    let error = refusal(json!({
        "window_mode": "borderless", "vsync": false, "confirm_seconds": 20, "keep": true
    }));
    assert_eq!(
        error,
        "keep skips the wait and confirm_seconds sets its time. Use one of them"
    );
}

#[test]
fn keep_and_a_time_need_a_value_that_waits() {
    for (name, value) in [("keep", json!(true)), ("confirm_seconds", json!(60))] {
        for vsync in [None, Some(false)] {
            let mut params = json!({ name: value });
            if let Some(vsync) = vsync {
                params["vsync"] = json!(vsync);
            }
            let mut game = Game::new();
            game.call("render.set_display", json!({ "window_mode": "borderless" }));

            let error = game
                .rpc
                .dispatch(&mut game.app, "render.set_display", params)
                .expect_err("the call must give an error");

            assert_eq!(
                error,
                format!(
                    "{name} needs a window_mode, mode, size or monitor. Call \
                     render.confirm_display (in MCP render_confirm_display) to keep the change \
                     that waits"
                )
            );
            let state = game.call("render.display", json!({}));
            assert_eq!(state["change"], "waiting", "{state}");
            assert_eq!(state["current"]["vsync"], true, "{state}");
        }
    }
}

#[test]
fn an_agent_confirms_or_reverts_a_change() {
    for (method, change, window_mode) in [
        (
            "render.confirm_display",
            json!({ "change": "kept" }),
            "borderless",
        ),
        (
            "render.revert_display",
            json!({ "change": "reverted", "reason": "player" }),
            "windowed",
        ),
    ] {
        let mut game = Game::new();
        game.call("render.set_display", json!({ "window_mode": "borderless" }));

        let result = game.call(method, json!({}));

        let mut expected = change;
        expected["current"] =
            json!({ "window_mode": window_mode, "vsync": true, "frame_limit": 0 });
        assert_eq!(result, expected);
        game.step(16);
        assert_eq!(game.call("render.set_display", json!({})), expected);
    }
}

#[test]
fn a_confirm_after_the_wait_tells_the_agent_that_the_change_went_back() {
    let mut game = Game::new();
    game.call("render.set_display", json!({ "window_mode": "borderless" }));
    game.step(16);

    let result = game.call("render.confirm_display", json!({}));

    assert_eq!(result["change"], "reverted");
    assert_eq!(result["reason"], "timeout");
    assert_eq!(result["current"]["window_mode"], "windowed");
}

#[test]
fn an_agent_reads_the_display() {
    let mut game = Game::new();
    let params = json!({ "mode": { "width": 1280, "height": 720, "refresh_rate": 60 } });
    game.call("render.set_display", params);
    game.step(5);

    let state = game.call("render.display", json!({}));

    assert_eq!(
        state["supports"],
        json!({
            "window_modes": ["windowed", "borderless", "fullscreen"],
            "modes": true, "sizes": true, "monitors": true, "vsync": true, "frame_limit": true
        })
    );
    assert_eq!(
        state["monitors"],
        json!([
            { "id": "headless-1", "width": 1920, "height": 1080, "primary": true },
            { "id": "headless-2", "width": 1920, "height": 1080, "primary": false }
        ])
    );
    // The player selected no monitor, and the window is on the first one.
    assert_eq!(state["current"]["monitor"], Value::Null);
    assert_eq!(state["window_monitor"], "headless-1");
    assert_eq!(
        state["modes"],
        json!([
            { "width": 1920, "height": 1080, "refresh_rate": 144 },
            { "width": 1920, "height": 1080, "refresh_rate": 60 },
            { "width": 1280, "height": 720, "refresh_rate": 60 }
        ])
    );
    assert_eq!(state["change"], "waiting");
    let seconds_left = state["seconds_left"].as_f64().unwrap();
    assert!((9.9..10.1).contains(&seconds_left), "{seconds_left}");
    assert_eq!(state["current"]["fullscreen_mode"], state["modes"][2]);
}
