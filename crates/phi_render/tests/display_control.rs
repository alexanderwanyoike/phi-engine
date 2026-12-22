//! The rules of a display change, on the headless display. No test needs a window.

use std::time::Duration;

use phi_core::{App, PauseReason, Time};
use phi_render::{
    Confirm, DisplayChange, DisplayControl, DisplayPatch, DisplaySettings, FrameLimit,
    RenderPlugin, RevertReason, WindowMode, WindowSize,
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

/// A change that waits, on a game that starts in a window.
fn waiting() -> DisplayControl {
    let mut control = DisplayControl::default();
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    control.apply(&patch, Confirm::default()).unwrap();
    control
}

fn reverted(reason: RevertReason) -> DisplayChange {
    DisplayChange::Reverted { reason }
}

#[test]
fn a_confirm_keeps_the_new_values() {
    let mut control = waiting();

    control.confirm();
    control.advance(Duration::from_secs(60));

    assert_eq!(control.change(), DisplayChange::Kept);
    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Borderless
    );
    assert_eq!(control.kept(), control.current());
}

#[test]
fn each_way_back_gives_the_old_values_and_its_reason() {
    let ways: [(fn(&mut DisplayControl), RevertReason); 3] = [
        (DisplayControl::revert, RevertReason::Player),
        (DisplayControl::window_lost, RevertReason::WindowLost),
        (
            |control| control.advance(Duration::from_secs(15)),
            RevertReason::Timeout,
        ),
    ];
    for (go_back, reason) in ways {
        let mut control = waiting();

        go_back(&mut control);

        assert_eq!(control.change(), reverted(reason));
        assert_eq!(control.current(), DisplayControl::default().current());
    }
}

#[test]
fn a_mode_that_the_system_refuses_gives_the_old_values() {
    for confirm in [Confirm::default(), Confirm::NotNeeded] {
        let mut control = DisplayControl::default();
        let mode = control.modes()[1];
        control.refuse_mode(mode);
        let patch = DisplayPatch {
            mode: Some(mode),
            ..DisplayPatch::default()
        };

        control.apply(&patch, confirm).unwrap();

        assert_eq!(control.change(), reverted(RevertReason::Refused));
        assert_eq!(control.current(), DisplayControl::default().current());
        assert_eq!(control.kept(), control.current());
    }
}

#[test]
fn a_confirm_or_a_way_back_with_no_change_does_nothing() {
    let mut control = DisplayControl::default();

    control.confirm();
    control.revert();
    control.window_lost();
    control.advance(Duration::from_secs(60));

    assert_eq!(control.change(), DisplayChange::None);
}

#[test]
fn a_second_change_starts_the_timer_again_and_goes_back_to_the_first_values() {
    let mut control = waiting();
    control.advance(Duration::from_secs(10));
    let patch = DisplayPatch {
        mode: Some(control.modes()[0]),
        ..DisplayPatch::default()
    };

    control.apply(&patch, Confirm::default()).unwrap();

    assert_eq!(
        control.change(),
        DisplayChange::Waiting { seconds_left: 15.0 }
    );
    control.revert();
    assert_eq!(control.current(), DisplayControl::default().current());
}

#[test]
fn the_same_change_again_starts_the_timer_again() {
    let mut control = waiting();
    control.advance(Duration::from_secs(10));
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };

    control.apply(&patch, Confirm::default()).unwrap();

    assert_eq!(
        control.change(),
        DisplayChange::Waiting { seconds_left: 15.0 }
    );
}

#[test]
fn vsync_and_the_frame_limit_apply_and_stay_with_no_confirm() {
    let patch = DisplayPatch {
        vsync: Some(false),
        frame_limit: Some(FrameLimit::try_from(120).unwrap()),
        ..DisplayPatch::default()
    };
    let mut control = DisplayControl::default();

    control.apply(&patch, Confirm::default()).unwrap();

    assert_eq!(control.change(), DisplayChange::None);
    assert!(!control.kept().settings.vsync);
    assert_eq!(control.kept(), control.current());

    let mut control = waiting();
    control.advance(Duration::from_secs(5));

    control.apply(&patch, Confirm::NotNeeded).unwrap();

    assert_eq!(
        control.change(),
        DisplayChange::Waiting { seconds_left: 10.0 },
        "a frame limit is no confirm and does not start the timer again"
    );
    control.revert();
    let settings = control.current().settings;
    assert_eq!(settings.window_mode, WindowMode::Windowed);
    assert!(!settings.vsync, "the revert changed the vsync");
    assert_eq!(settings.frame_limit, FrameLimit::try_from(120).unwrap());
}

#[test]
fn a_change_that_needs_no_confirm_is_kept_at_once() {
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    for mut control in [DisplayControl::default(), waiting()] {
        control.apply(&patch, Confirm::NotNeeded).unwrap();

        assert_eq!(control.change(), DisplayChange::Kept);
        assert_eq!(control.kept().settings.window_mode, WindowMode::Borderless);
    }
}

#[test]
fn a_value_that_the_display_has_now_needs_no_confirm() {
    let mut control = DisplayControl::default();
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Windowed),
        ..DisplayPatch::default()
    };

    control.apply(&patch, Confirm::default()).unwrap();

    assert_eq!(control.change(), DisplayChange::None);
}

#[test]
fn the_timer_also_ends_in_a_paused_game() {
    let mut app = game();
    app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    *display(&mut app) = waiting();

    step(&mut app, 15);

    assert_eq!(display(&mut app).change(), reverted(RevertReason::Timeout));
}

fn apply(control: &mut DisplayControl, patch: DisplayPatch) {
    control.apply(&patch, Confirm::default()).unwrap();
    control.confirm();
}

#[test]
fn a_mode_and_a_size_each_keep_the_value_of_the_other() {
    let mut control = DisplayControl::default();
    let mode = control.modes()[2];
    let size = WindowSize {
        width: 960,
        height: 540,
    };

    let from_size = DisplayPatch {
        size: Some(size),
        ..DisplayPatch::default()
    };
    let from_mode = DisplayPatch {
        mode: Some(mode),
        ..DisplayPatch::default()
    };
    let window_mode = |window_mode| DisplayPatch {
        window_mode: Some(window_mode),
        ..DisplayPatch::default()
    };
    // Each step gives the window mode after it. The size and the mode stay after they are set.
    for (patch, expected) in [
        (from_mode.clone(), WindowMode::Fullscreen),
        (from_size, WindowMode::Windowed),
        (window_mode(WindowMode::Fullscreen), WindowMode::Fullscreen),
        (window_mode(WindowMode::Borderless), WindowMode::Borderless),
        (from_mode, WindowMode::Fullscreen),
        (window_mode(WindowMode::Windowed), WindowMode::Windowed),
    ] {
        let first = control.current().fullscreen_mode.is_none();
        apply(&mut control, patch);

        let values = control.current();
        assert_eq!(values.settings.window_mode, expected);
        assert_eq!(values.fullscreen_mode, Some(mode));
        assert_eq!(values.window_size, (!first).then_some(size));
    }
}

#[test]
fn a_new_monitor_uses_its_current_mode_in_exclusive_fullscreen() {
    let mut control = DisplayControl::default();
    let mode = control.modes()[2];
    let to = |index: usize| DisplayPatch {
        monitor: Some(DisplayControl::default().monitors()[index].id.clone()),
        ..DisplayPatch::default()
    };
    apply(
        &mut control,
        DisplayPatch {
            mode: Some(mode),
            ..DisplayPatch::default()
        },
    );

    control.apply(&to(1), Confirm::default()).unwrap();

    assert!(matches!(control.change(), DisplayChange::Waiting { .. }));
    let values = control.current();
    assert_eq!(values.monitor.as_deref(), Some("headless-2"));
    assert_eq!(values.settings.window_mode, WindowMode::Fullscreen);
    assert_eq!(values.fullscreen_mode, None);

    control.revert();
    assert_eq!(control.current().fullscreen_mode, Some(mode));
    assert_eq!(control.current().monitor, None);
}

#[test]
fn a_window_that_moves_to_another_monitor_keeps_its_fullscreen_mode() {
    let mut control = DisplayControl::default();
    let mode = control.modes()[2];
    for patch in [
        DisplayPatch {
            mode: Some(mode),
            ..DisplayPatch::default()
        },
        DisplayPatch {
            window_mode: Some(WindowMode::Windowed),
            ..DisplayPatch::default()
        },
        DisplayPatch {
            monitor: Some("headless-2".to_owned()),
            ..DisplayPatch::default()
        },
    ] {
        apply(&mut control, patch);
    }

    assert_eq!(control.current().fullscreen_mode, Some(mode));
}
