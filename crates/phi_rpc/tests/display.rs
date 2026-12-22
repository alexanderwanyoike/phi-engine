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
        self.app.world.get_resource().expect("the display control")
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
            "next": "Call render.confirm_display to keep this change, or it goes back. \
                     Use keep: true to skip the wait.",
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
