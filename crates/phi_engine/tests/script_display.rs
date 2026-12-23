//! Scripts read and change the display of the player.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use phi_core::{App, Name, PauseReason, Time};
use phi_engine::storage::{Storage, StorageTarget};
use phi_engine::LoadedProject;
use phi_input::{InputState, KeyCode};
use phi_render::{
    Confirm, DisplayControl, DisplayMode, DisplayPatch, DisplaySupport, DisplayValues,
    MonitorLists, WindowMode, WindowSize,
};
use phi_script::{ScriptChanges, ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

#[path = "support/styled_text.rs"]
mod styled_text;
#[path = "support/visible_elements.rs"]
mod visible_elements;
use styled_text::styled_text;

const DT: f32 = 1.0 / 60.0;
const HD: DisplayMode = DisplayMode {
    width: 1280,
    height: 720,
    refresh_rate: 60,
};

const NEXT_SCENE: &str = "scenes/next.scn";

/// A scene with one entity that has the script `component`.
fn scene(component: &str, props: &Value) -> String {
    json!({
        "version": 22,
        "entities": [{
            "name": "Script",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    })
    .to_string()
}

/// A game with no window and one entity that has the script `component`, before its first frame.
fn build(component: &str, props: &Value) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_display/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Script display'\nentry_scene = 'scenes/main.scn'\n",
        BTreeMap::from([
            ("scenes/main.scn".to_owned(), scene(component, props)),
            (NEXT_SCENE.to_owned(), scene("ReadDisplay", &json!({}))),
        ]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

/// A game whose script makes these calls, one list for each frame.
fn calls(frames: &Value) -> App {
    build("CallDisplay", &json!({ "frames": frames }))
}

fn display(app: &mut App) -> &mut DisplayControl {
    app.world.get_resource_mut::<DisplayControl>().unwrap()
}

fn current(app: &mut App) -> DisplayValues {
    display(app).current().clone()
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

/// The values that a script reported in the name of an entity, after `label`.
fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let entities = app.world.entities().into_iter();
    let mut names = entities.filter_map(|entity| app.world.get_component::<Name>(entity));
    let json = names.find_map(|name| name.0.strip_prefix(&prefix));
    let error = script_error(app);
    serde_json::from_str(json.unwrap_or_else(|| panic!("no report {label}: {error:?}"))).unwrap()
}

/// Runs the next frame, and gives the change that the script reads after its calls.
fn next_change(app: &mut App, frame: u32) -> Value {
    app.tick(DT);
    report(app, &format!("frame {frame}"))["change"].clone()
}

#[test]
fn a_script_gets_the_display_in_its_first_step() {
    let mut app = build("ReadDisplay", &json!({}));
    app.tick(DT);

    let monitor = |id: &str, primary: bool| json!({ "id": id, "width": 1920, "height": 1080, "primary": primary });
    let mode = |width: u32, height: u32, rate: u32| json!({ "width": width, "height": height, "refreshRate": rate });
    assert_eq!(
        report(&app, "display"),
        json!({
            "supports": {
                "windowModes": ["windowed", "borderless", "fullscreen"],
                "modes": true,
                "sizes": true,
                "monitors": true,
                "vsync": true,
                "frameLimit": true,
            },
            "monitors": [monitor("headless-1", true), monitor("headless-2", false)],
            "windowMonitor": "headless-1",
            "modes": [mode(1920, 1080, 144), mode(1920, 1080, 60), mode(1280, 720, 60)],
            "current": {
                "windowMode": "windowed",
                "mode": null,
                "size": null,
                "monitor": null,
                "vsync": true,
                "frameLimit": 0,
            },
            "change": { "state": "none" },
        })
    );
}

/// The host reads the monitors again after the window moved to another monitor.
fn move_window(app: &mut App, window_monitor: Option<&str>, modes: &[DisplayMode]) {
    let control = display(app);
    let monitors = control.monitors().to_vec();
    control.show_monitors(MonitorLists {
        monitors,
        window_monitor: window_monitor.map(str::to_owned),
        modes: modes.to_vec(),
    });
}

#[test]
fn a_script_reads_the_monitor_of_the_window_and_its_modes_in_the_next_step_after_a_move() {
    let folder = tempfile::tempdir().unwrap();
    let app = calls(&json!([[], [{ "call": "save" }], []]));
    let mut app = with_settings_in(folder.path(), app);
    app.tick(DT);
    assert_eq!(report(&app, "frame 1")["windowMonitor"], "headless-1");

    move_window(&mut app, Some("headless-2"), &[HD]);
    app.tick(DT);

    let frame = report(&app, "frame 2");
    assert_eq!(frame["windowMonitor"], "headless-2");
    let hd = json!({ "width": 1280, "height": 720, "refreshRate": 60 });
    assert_eq!(frame["modes"], json!([hd]));
    // The monitor of the window is not a value of the player, so the file gets no monitor.
    assert_eq!(frame["current"]["monitor"], Value::Null);
    let file = settings_file(&mut app, folder.path());
    assert!(!file.contains("monitor"), "{file}");

    // A monitor that is not in the list, or a display with no list, gives no monitor.
    move_window(&mut app, Some("DP-9"), &[HD]);
    app.tick(DT);
    assert_eq!(report(&app, "frame 3")["windowMonitor"], Value::Null);
}

#[test]
fn a_script_applies_a_mode_and_reads_the_time_that_is_left() {
    let mode = json!({ "width": 1280, "height": 720, "refreshRate": 60 });
    let mut app = calls(&json!([[{ "call": "apply", "patch": { "mode": mode } }]]));

    app.tick(DT);

    let first = report(&app, "frame 1");
    assert_eq!(first["errors"], json!([]));
    assert_eq!(
        first["change"],
        json!({ "state": "waiting", "secondsLeft": 15 })
    );
    assert_eq!(first["current"]["windowMode"], "fullscreen");
    assert_eq!(first["current"]["mode"], mode);
    assert_eq!(
        current(&mut app).settings.window_mode,
        WindowMode::Fullscreen
    );
    assert_eq!(current(&mut app).fullscreen_mode, Some(HD));

    let second = next_change(&mut app, 2);
    assert_eq!(second["state"], "waiting");
    let left = second["secondsLeft"].as_f64().unwrap();
    assert!((14.9..15.0).contains(&left), "{left}");
}

#[test]
fn a_script_sets_all_values_in_one_patch() {
    let patch = json!({
        "size": { "width": 640, "height": 360 },
        "monitor": "headless-2",
        "vsync": false,
        "frameLimit": 120,
    });
    let mut app = calls(&json!([[{ "call": "apply", "patch": patch }]]));

    app.tick(DT);

    let expected = json!({
        "windowMode": "windowed",
        "mode": null,
        "size": { "width": 640, "height": 360 },
        "monitor": "headless-2",
        "vsync": false,
        "frameLimit": 120,
    });
    assert_eq!(report(&app, "frame 1")["current"], expected);
    app.tick(DT);
    assert_eq!(report(&app, "frame 2")["current"], expected);
}

#[test]
fn a_script_reads_how_a_change_ended() {
    let borderless = json!({ "call": "apply", "patch": { "windowMode": "borderless" } });
    let kept = json!({ "state": "kept" });
    let reverted = json!({ "state": "reverted", "reason": "player" });
    for (call, change, window_mode) in [
        ("confirm", kept, WindowMode::Borderless),
        ("revert", reverted, WindowMode::Windowed),
    ] {
        let mut app = calls(&json!([[borderless], [{ "call": call }]]));

        app.tick(DT);
        // The end is there in the step of the call, and in the next one.
        assert_eq!(next_change(&mut app, 2), change);
        assert_eq!(next_change(&mut app, 3), change);

        assert_eq!(current(&mut app).settings.window_mode, window_mode);
    }
}

#[test]
fn a_change_with_no_confirm_goes_back_at_the_end_of_its_time() {
    let mut app = calls(&json!([[{
        "call": "apply",
        "patch": { "windowMode": "borderless" },
        "options": { "confirmSeconds": 5 },
    }]]));
    app.tick(DT);
    assert_eq!(report(&app, "frame 1")["change"]["secondsLeft"], 5.0);

    let last = 302;
    for _ in 2..last {
        app.tick(DT);
    }

    assert_eq!(
        next_change(&mut app, last),
        json!({ "state": "reverted", "reason": "timeout" })
    );
    assert_eq!(current(&mut app).settings.window_mode, WindowMode::Windowed);
}

#[test]
fn a_script_reads_that_the_system_refused_a_mode() {
    let mode = json!({ "width": 1280, "height": 720, "refreshRate": 60 });
    let mut app = calls(&json!([[{ "call": "apply", "patch": { "mode": mode } }]]));
    display(&mut app).refuse_mode(HD);

    app.tick(DT);

    let report = report(&app, "frame 1");
    assert_eq!(report["errors"], json!([]));
    assert_eq!(
        report["change"],
        json!({ "state": "reverted", "reason": "refused" })
    );
    assert_eq!(report["current"]["windowMode"], "windowed");
}

#[test]
fn a_script_sees_the_change_of_an_agent_in_the_next_step() {
    let mut app = calls(&json!([]));
    app.tick(DT);
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    display(&mut app).apply(&patch, Confirm::NotNeeded).unwrap();

    assert_eq!(next_change(&mut app, 2), json!({ "state": "kept" }));
    assert_eq!(
        report(&app, "frame 2")["current"]["windowMode"],
        "borderless"
    );
}

/// The time goes on, and the new scripts get the change that waits in their first step.
fn check_that_the_change_still_waits(mut app: App, frames: u32) {
    let left = report(&app, "display")["change"]["secondsLeft"].as_f64();
    let left = left.expect("the change waits");
    assert!((14.0..15.0).contains(&left), "{left}");
    assert_eq!(
        current(&mut app).settings.window_mode,
        WindowMode::Borderless
    );

    for _ in frames..15 * 60 + 2 {
        app.tick(DT);
    }
    assert_eq!(current(&mut app).settings.window_mode, WindowMode::Windowed);
    assert_eq!(script_error(&app), None);
}

#[test]
fn a_change_still_waits_after_a_reload_of_the_scripts() {
    let mut app = build("ReadDisplay", &json!({}));
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    display(&mut app).apply(&patch, Confirm::default()).unwrap();
    for _ in 0..10 {
        app.tick(DT);
    }

    app.world.resource_or_default::<ScriptChanges>().record();
    app.tick(DT);
    app.tick(DT);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.reload_count, 2);
    check_that_the_change_still_waits(app, 12);
}

#[test]
fn a_change_still_waits_after_a_scene_change() {
    let mut app = calls(&json!([
        [{ "call": "apply", "patch": { "windowMode": "borderless" } }],
        [{ "call": "next" }],
    ]));
    for _ in 0..4 {
        app.tick(DT);
    }

    check_that_the_change_still_waits(app, 4);
}

/// The reset gives the display the values from before the step, so nothing changed for Rust. The
/// scripts saw the change that the reset ended.
#[test]
fn a_reset_after_a_change_in_one_step_shows_in_the_next_step() {
    let apply = json!({ "call": "apply", "patch": { "windowMode": "borderless" } });
    let mut app = calls(&json!([
        [apply, { "call": "revert" }],
        [apply, { "call": "reset" }],
    ]));
    let reverted = json!({ "state": "reverted", "reason": "player" });
    assert_eq!(next_change(&mut app, 1), reverted);
    app.tick(DT);

    assert_eq!(next_change(&mut app, 3), reverted);
    assert_eq!(report(&app, "frame 3")["current"]["windowMode"], "windowed");
}

/// The game with its settings file in the folder.
fn with_settings_in(folder: &Path, mut app: App) -> App {
    let path = folder.to_owned();
    app.insert_resource(Storage::open(
        StorageTarget::GameFolder { path },
        "Script display",
    ));
    app
}

fn settings_file(app: &mut App, folder: &Path) -> String {
    app.world.get_resource_mut::<Storage>().unwrap().finish();
    fs::read_to_string(folder.join("settings.toml")).unwrap()
}

#[test]
fn a_confirm_and_a_save_in_one_step_save_the_new_values() {
    let folder = tempfile::tempdir().unwrap();
    let app = calls(&json!([
        [{ "call": "apply", "patch": { "windowMode": "borderless" } }],
        [{ "call": "confirm" }, { "call": "save" }],
    ]));
    let mut app = with_settings_in(folder.path(), app);

    app.tick(DT);
    app.tick(DT);

    let file = settings_file(&mut app, folder.path());
    assert!(file.contains("window_mode = \"borderless\""), "{file}");
}

/// The file and the window must have the same values. A page has no next step after an error.
#[test]
fn a_step_that_confirms_and_saves_and_then_fails_keeps_the_confirm() {
    let folder = tempfile::tempdir().unwrap();
    let app = calls(&json!([
        [{ "call": "apply", "patch": { "windowMode": "borderless" } }],
        [
            { "call": "apply", "patch": { "vsync": false } },
            { "call": "confirm" },
            { "call": "save" },
            { "call": "fail" },
        ],
    ]));
    let mut app = with_settings_in(folder.path(), app);

    app.tick(DT);
    app.tick(DT);

    let error = script_error(&app).expect("the second step fails");
    assert!(error.contains("This step fails."), "{error}");
    let file = settings_file(&mut app, folder.path());
    assert!(file.contains("window_mode = \"borderless\""), "{file}");
    assert!(file.contains("vsync = false"), "{file}");
    assert_eq!(next_change(&mut app, 3), json!({ "state": "kept" }));
    let kept = display(&mut app).kept().settings;
    assert_eq!(
        (kept.window_mode, kept.vsync),
        (WindowMode::Borderless, false)
    );
}

#[test]
fn a_wrong_change_gives_an_error_at_the_call_and_changes_nothing() {
    let mode = json!({ "width": 1280, "height": 720, "refreshRate": 60 });
    let size = json!({ "width": 640, "height": 360 });
    let cases = [
        (
            json!({ "mode": { "width": 800, "height": 600, "refreshRate": 60 } }),
            "RangeError: Display.apply cannot use the mode 800 x 600 at 60 Hz here. Display.modes \
             starts with 1920 x 1080 at 144 Hz, 1920 x 1080 at 60 Hz, 1280 x 720 at 60 Hz.",
        ),
        (
            json!({ "monitor": "DP-9" }),
            "RangeError: Display.apply cannot find the monitor 'DP-9'. Use the id of an item of \
             Display.monitors, such as 'headless-1'.",
        ),
        (
            json!({ "mode": mode, "size": size }),
            "Error: Display.apply got a mode and a size. mode is for fullscreen and size is for a \
             window. Use one of them.",
        ),
        (
            json!({ "mode": mode, "windowMode": "windowed" }),
            "Error: Display.apply got a mode and the window mode 'windowed'. mode is for \
             'fullscreen'. Use one of them.",
        ),
        (
            json!({ "size": size, "windowMode": "fullscreen" }),
            "Error: Display.apply got a size and the window mode 'fullscreen'. size is for \
             'windowed'. Use one of them.",
        ),
        (
            json!({ "size": { "width": 0, "height": 360 } }),
            "RangeError: Display.apply needs a size with a width and a height of 1 to 16384 \
             pixels, such as { width: 1280, height: 720 }.",
        ),
        (
            json!({ "windowmode": "windowed" }),
            "TypeError: Display.apply does not know the option 'windowmode'. Did you mean \
             'windowMode'?",
        ),
    ];
    let frames: Vec<_> = cases
        .iter()
        .map(|(patch, _)| json!([{ "call": "apply", "patch": patch }]))
        .collect();
    let mut app = calls(&json!(frames));
    let before = current(&mut app);

    for (index, (_, error)) in cases.iter().enumerate() {
        app.tick(DT);
        let report = report(&app, &format!("frame {}", index + 1));
        assert_eq!(report["errors"], json!([error]));
        assert_eq!(report["change"], json!({ "state": "none" }));
    }

    assert_eq!(current(&mut app), before);
    assert_eq!(script_error(&app), None);
}

#[test]
fn a_wrong_time_for_the_confirm_gives_an_error_at_the_call() {
    let mut app = calls(&json!([[{
        "call": "apply",
        "patch": { "windowMode": "borderless" },
        "options": { "confirmSeconds": 90 },
    }]]));

    app.tick(DT);

    assert_eq!(
        report(&app, "frame 1")["errors"],
        json!([
            "RangeError: Display.apply needs a confirmSeconds from 5 to 60 seconds, such as 15. It \
             got 90."
        ])
    );
}

/// JavaScript has no types, so Rust reads each value. JSON writes `NaN` as `null`.
#[test]
fn a_value_that_the_display_cannot_read_gives_an_error_at_the_call() {
    let cases = [
        (
            json!({ "windowMode": "maximized" }),
            "windowMode \"maximized\"",
        ),
        (json!({ "frameLimit": 10 }), "frameLimit 10"),
        (json!({ "frameLimit": null }), "frameLimit null"),
        (
            json!({ "size": { "width": 640.5 } }),
            "size {\"width\":640.5}",
        ),
        (
            json!({ "mode": { "width": 1280 } }),
            "mode {\"width\":1280}",
        ),
    ];
    let mut frames: Vec<_> = cases
        .iter()
        .map(|(patch, _)| json!([{ "call": "apply", "patch": patch }]))
        .collect();
    frames.push(json!([{
        "call": "apply",
        "patch": { "windowMode": "borderless" },
        "options": { "confirmSeconds": null },
    }]));
    let mut app = calls(&json!(frames));

    let values = cases.iter().map(|(_, value)| *value);
    for (index, value) in values.chain(["confirmSeconds null"]).enumerate() {
        app.tick(DT);
        let report = report(&app, &format!("frame {}", index + 1));
        let error = report["errors"][0].as_str().unwrap_or_default();
        assert!(
            error.starts_with(&format!(
                "RangeError: Display.apply cannot use the {value}: "
            )),
            "{value}: {error}"
        );
        assert_eq!(report["change"], json!({ "state": "none" }));
    }
}

#[test]
fn a_target_with_no_exclusive_fullscreen_refuses_it_at_the_call() {
    let mode = json!({ "width": 1280, "height": 720, "refreshRate": 60 });
    let mut app = calls(&json!([[
        { "call": "apply", "patch": { "windowMode": "fullscreen" } },
        { "call": "apply", "patch": { "mode": mode } },
    ]]));
    display(&mut app).remove_fullscreen();

    app.tick(DT);

    assert_eq!(
        report(&app, "frame 1")["errors"],
        json!([
            "RangeError: Display.apply cannot use the window mode 'fullscreen' here. \
             Display.supports.windowModes has windowed, borderless.",
            "RangeError: Display.apply cannot change mode here, because Display.supports.modes is \
             false.",
        ])
    );
}

/// Each error has the names that the script knows, for the value and for the support.
#[test]
fn a_target_that_can_change_nothing_names_the_value_and_its_support() {
    let cases = [
        (
            json!({ "mode": { "width": 1280, "height": 720, "refreshRate": 60 } }),
            "mode",
            "modes",
        ),
        (
            json!({ "size": { "width": 640, "height": 360 } }),
            "size",
            "sizes",
        ),
        (json!({ "monitor": "headless-2" }), "monitor", "monitors"),
        (json!({ "vsync": false }), "vsync", "vsync"),
        (json!({ "frameLimit": 60 }), "frameLimit", "frameLimit"),
    ];
    let patches: Vec<_> = cases
        .iter()
        .map(|(patch, ..)| json!({ "call": "apply", "patch": patch }))
        .collect();
    let mut app = calls(&json!([patches]));
    display(&mut app).use_window_host(DisplaySupport {
        window_modes: vec![WindowMode::Windowed],
        modes: false,
        sizes: false,
        monitors: false,
        vsync: false,
        frame_limit: false,
    });

    app.tick(DT);

    let errors = cases.map(|(_, value, support)| {
        format!(
            "RangeError: Display.apply cannot change {value} here, because \
             Display.supports.{support} is false."
        )
    });
    assert_eq!(report(&app, "frame 1")["errors"], json!(errors));
}

#[test]
fn a_call_between_two_steps_gives_an_error_and_changes_nothing() {
    let mut app = build("CallDisplayBetweenSteps", &json!({}));

    app.tick(DT);
    app.tick(DT);
    app.tick(DT);

    let errors = ["apply()", "confirm()", "revert()"]
        .map(|call| format!("Error: Use Display.{call} during a game step, such as in onStart()."));
    assert_eq!(
        report(&app, "between"),
        json!({ "errors": errors, "change": { "state": "none" } })
    );
}

/// The scripts have no display before their first step, so a value there would be wrong.
#[test]
fn a_read_before_the_first_step_gives_an_error() {
    let mut app = build("ReadDisplay", &json!({}));

    app.tick(DT);

    assert_eq!(
        report(&app, "module"),
        json!({ "error": "Error: Use Display.modes during a game step, such as in onStart()." })
    );
}

/// The call checks the values, so a later change of the object must not reach the window.
#[test]
fn a_change_of_the_patch_after_the_call_does_nothing() {
    let mut app = build("ChangePatchAfterCall", &json!({}));

    app.tick(DT);

    assert_eq!(script_error(&app), None);
    let size = WindowSize {
        width: 640,
        height: 360,
    };
    assert_eq!(current(&mut app).window_size, Some(size));
}

#[test]
fn a_patch_with_a_json_form_of_its_own_gives_the_values_that_the_call_checks() {
    let mut app = build("ApplyPatchOfClass", &json!({}));

    app.tick(DT);

    assert_eq!(script_error(&app), None);
    assert_eq!(
        current(&mut app).settings.window_mode,
        WindowMode::Borderless
    );
}

#[test]
fn a_2d_game_sets_its_window_to_a_multiple_of_its_picture() {
    let mut app = build("WindowScale", &json!({ "scale": 3 }));

    app.tick(DT);

    let size = WindowSize {
        width: 960,
        height: 540,
    };
    assert_eq!(current(&mut app).window_size, Some(size));
    assert_eq!(script_error(&app), None);
}

/// A settings menu with a prompt. One menu stays on the screen while the prompt shows, and the
/// menu of docs/SCRIPTING.md hides.
mod menu {
    use phi_engine::ui::ElementProps;

    use super::visible_elements::visible_elements;
    use super::*;

    const DOCS_MENU: &str = "DocsDisplayMenu";
    const MENUS: [&str; 2] = ["DisplayMenu", DOCS_MENU];

    const PROMPT: &str = "Keep these settings?";

    fn start(menu: &str, folder: &Path) -> App {
        let mut app = with_settings_in(folder, build(menu, &json!({})));
        run(&mut app, 2);
        assert_eq!(script_error(&app), None);
        app
    }

    fn run(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.tick(DT);
        }
    }

    fn press(app: &mut App, key: KeyCode) {
        for down in [true, false] {
            app.world
                .get_resource_mut::<InputState>()
                .unwrap()
                .set_key(key, down);
            run(app, 2);
        }
    }

    fn prompt(app: &App) -> Option<String> {
        styled_text(app, PROMPT).map(|(text, _)| text.content)
    }

    /// Selects borderless, the second option of the first choice.
    fn select_borderless(app: &mut App) {
        press(app, KeyCode::Down);
        press(app, KeyCode::Right);
        assert_eq!(current(app).settings.window_mode, WindowMode::Borderless);
    }

    /// The option that each choice on the screen shows.
    fn choices(app: &App) -> Vec<String> {
        let elements = visible_elements(app, None).flat_map(|(_, elements)| elements);
        elements
            .filter_map(|element| match element {
                ElementProps::Choice(choice) => Some(choice.options[choice.selected].clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn keep_keeps_and_saves_the_new_window_mode() {
        for menu in MENUS {
            let folder = tempfile::tempdir().unwrap();
            let mut app = start(menu, folder.path());
            assert_eq!(prompt(&app), None);

            select_borderless(&mut app);
            let text = prompt(&app).expect("the prompt shows");
            assert_eq!(text, "Keep these settings? Revert in 15 s");
            press(&mut app, KeyCode::Enter);

            assert_eq!(prompt(&app), None);
            assert_eq!(
                display(&mut app).kept().settings.window_mode,
                WindowMode::Borderless
            );
            let file = settings_file(&mut app, folder.path());
            assert!(file.contains("window_mode = \"borderless\""), "{file}");
        }
    }

    /// Ends the wait with the button Revert, and with no input.
    const ENDS: [fn(&mut App); 2] = [
        |app| {
            press(app, KeyCode::Down);
            press(app, KeyCode::Enter);
        },
        |app| run(app, 15 * 60 + 2),
    ];

    #[test]
    fn revert_and_the_end_of_the_time_put_the_old_window_mode_back() {
        for menu in MENUS {
            for end in ENDS {
                let folder = tempfile::tempdir().unwrap();
                let mut app = start(menu, folder.path());
                select_borderless(&mut app);

                end(&mut app);

                assert_eq!(prompt(&app), None);
                assert_eq!(current(&mut app).settings.window_mode, WindowMode::Windowed);
                assert!(!folder.path().join("settings.toml").exists());
            }
        }
    }

    const DOWN_TO_THE_RESOLUTION: [KeyCode; 2] = [KeyCode::Down, KeyCode::Down];
    /// The button is below the choice of the resolution.
    const USE: [KeyCode; 2] = [KeyCode::Down, KeyCode::Enter];

    fn start_at_the_resolution(folder: &Path) -> App {
        let mut app = start(DOCS_MENU, folder);
        press_all(&mut app, &DOWN_TO_THE_RESOLUTION);
        app
    }

    fn press_all(app: &mut App, keys: &[KeyCode]) {
        for key in keys {
            press(app, *key);
        }
    }

    #[test]
    fn a_player_goes_past_a_mode_that_the_system_refuses() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = start_at_the_resolution(folder.path());
        let modes = display(&mut app).modes().to_vec();
        display(&mut app).refuse_mode(modes[1]);

        press(&mut app, KeyCode::Right);
        assert_eq!(current(&mut app).fullscreen_mode, None, "only a selection");
        press_all(&mut app, &USE);
        assert_eq!(current(&mut app).fullscreen_mode, None);
        assert_eq!(choices(&app), ["windowed", "1920 x 1080 at 60 Hz"]);

        press_all(&mut app, &[KeyCode::Up, KeyCode::Right]);
        press_all(&mut app, &USE);
        assert_eq!(current(&mut app).fullscreen_mode, Some(modes[2]));
        assert!(prompt(&app).is_some());
    }

    #[test]
    fn a_player_uses_the_resolution_that_the_menu_shows_first() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = start_at_the_resolution(folder.path());
        let first = display(&mut app).modes()[0];

        press_all(&mut app, &USE);

        assert_eq!(current(&mut app).fullscreen_mode, Some(first));
        assert_eq!(choices(&app), Vec::<String>::new(), "the menu hides");
    }

    #[test]
    fn the_selected_resolution_stays_after_the_way_back_and_the_window_mode_does_not() {
        for end in ENDS {
            let folder = tempfile::tempdir().unwrap();
            let mut app = start_at_the_resolution(folder.path());
            press(&mut app, KeyCode::Right);
            press_all(&mut app, &USE);

            end(&mut app);

            assert_eq!(choices(&app), ["windowed", "1920 x 1080 at 60 Hz"]);
            assert_eq!(current(&mut app).settings.window_mode, WindowMode::Windowed);
        }
    }

    #[test]
    fn the_menu_starts_with_the_resolution_of_now() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = with_settings_in(folder.path(), build(DOCS_MENU, &json!({})));
        let mode = display(&mut app).modes()[2];
        let patch = DisplayPatch {
            mode: Some(mode),
            ..DisplayPatch::default()
        };
        display(&mut app).apply(&patch, Confirm::NotNeeded).unwrap();

        run(&mut app, 2);

        assert_eq!(choices(&app), ["fullscreen", "1280 x 720 at 60 Hz"]);
    }

    #[test]
    fn the_prompt_works_while_the_game_is_paused() {
        for menu in MENUS {
            let folder = tempfile::tempdir().unwrap();
            let mut app = start(menu, folder.path());
            app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);

            select_borderless(&mut app);
            run(&mut app, 60);
            let text = prompt(&app).expect("the prompt shows");
            assert_eq!(text, "Keep these settings? Revert in 14 s");
            press(&mut app, KeyCode::Enter);

            assert_eq!(prompt(&app), None);
            assert_eq!(
                display(&mut app).kept().settings.window_mode,
                WindowMode::Borderless
            );
        }
    }
}
