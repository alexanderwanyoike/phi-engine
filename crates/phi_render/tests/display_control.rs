//! The rules of a display change, on the headless display. No test needs a window.

use phi_core::App;
use phi_render::{
    Confirm, DisplayChange, DisplayControl, DisplayPatch, DisplaySettings, RenderPlugin,
    RevertReason, WindowMode,
};

/// A game with no window, in a window of `phi.toml`.
fn game() -> App {
    let mut app = App::new();
    app.add_plugin(RenderPlugin)
        .insert_resource(DisplayControl::new(DisplaySettings::default()));
    app
}

fn display(app: &mut App) -> &mut DisplayControl {
    app.world.get_resource_mut().expect("the display control")
}

fn step(app: &mut App, seconds: u32) {
    for _ in 0..seconds * 60 {
        app.tick(1.0 / 60.0);
    }
}

#[test]
fn a_mode_that_nobody_confirms_goes_back_after_15_seconds() {
    let mut app = game();
    let control = display(&mut app);
    let before = control.current().clone();
    let mode = control.modes()[1];
    let patch = DisplayPatch {
        mode: Some(mode),
        ..DisplayPatch::default()
    };

    control.apply(&patch, Confirm::default()).unwrap();

    assert_eq!(control.current().fullscreen_mode, Some(mode));
    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Fullscreen
    );
    assert_eq!(control.kept(), &before);
    assert_eq!(
        control.change(),
        DisplayChange::Waiting { seconds_left: 15.0 }
    );

    step(&mut app, 14);
    let DisplayChange::Waiting { seconds_left } = display(&mut app).change() else {
        panic!("the change does not wait after 14 seconds");
    };
    assert!((seconds_left - 1.0).abs() < 0.01, "{seconds_left} s left");

    step(&mut app, 1);
    let control = display(&mut app);
    assert_eq!(control.current(), &before);
    assert_eq!(
        control.change(),
        DisplayChange::Reverted {
            reason: RevertReason::Timeout
        }
    );
}
