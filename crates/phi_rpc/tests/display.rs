use phi_core::App;
use phi_render::{DisplayChange, DisplayControl, DisplaySettings, FrameLimit, WindowMode};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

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
    assert_eq!(result, serde_json::to_value(settings).unwrap());
}

#[test]
fn set_display_changes_the_window_mode() {
    let mut app = App::new();

    dispatcher()
        .dispatch(
            &mut app,
            "render.set_display",
            json!({ "window_mode": "borderless" }),
        )
        .unwrap();

    let display = app.world.get_resource::<DisplayControl>().unwrap();
    assert_eq!(
        display.current().settings.window_mode,
        WindowMode::Borderless
    );
    assert_eq!(display.change(), DisplayChange::Kept);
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
