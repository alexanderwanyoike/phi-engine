//! The rules of a display change, on the headless display. No test needs a window.

use std::time::Duration;

use phi_core::{App, PauseReason, Time};
use phi_render::{
    Confirm, DisplayChange, DisplayControl, DisplayMode, DisplayPatch, DisplaySettings,
    DisplaySupport, FrameLimit, RenderPlugin, RevertReason, WindowMode, WindowSize,
};

/// A game with no window, in a window of `phi.toml`.
fn game() -> App {
    let mut app = App::new();
    app.add_plugin(RenderPlugin)
        .insert_resource(DisplayControl::new(DisplaySettings::default()));
    app
}

fn to_window_mode(window_mode: WindowMode) -> DisplayPatch {
    DisplayPatch {
        window_mode: Some(window_mode),
        ..DisplayPatch::default()
    }
}

fn to_mode(mode: DisplayMode) -> DisplayPatch {
    DisplayPatch {
        mode: Some(mode),
        ..DisplayPatch::default()
    }
}

fn to_size(size: WindowSize) -> DisplayPatch {
    DisplayPatch {
        size: Some(size),
        ..DisplayPatch::default()
    }
}

fn to_monitor(id: &str) -> DisplayPatch {
    DisplayPatch {
        monitor: Some(id.to_owned()),
        ..DisplayPatch::default()
    }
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
    let patch = to_mode(mode);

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
    let patch = to_window_mode(WindowMode::Borderless);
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
    type WayBack = fn(&mut DisplayControl);
    let ways: [(WayBack, RevertReason); 3] = [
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
        let patch = to_mode(mode);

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
    let patch = to_mode(control.modes()[0]);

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
    let patch = to_window_mode(WindowMode::Borderless);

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
    let patch = to_window_mode(WindowMode::Borderless);
    for mut control in [DisplayControl::default(), waiting()] {
        control.apply(&patch, Confirm::NotNeeded).unwrap();

        assert_eq!(control.change(), DisplayChange::Kept);
        assert_eq!(control.kept().settings.window_mode, WindowMode::Borderless);
    }
}

#[test]
fn a_change_that_needs_no_confirm_drops_the_values_that_wait() {
    let mut control = DisplayControl::default();
    let mut expected = control.kept().clone();
    expected.settings.window_mode = WindowMode::Borderless;
    let mode = control.modes()[2];
    control.apply(&to_mode(mode), Confirm::default()).unwrap();

    let patch = to_window_mode(WindowMode::Borderless);
    control.apply(&patch, Confirm::NotNeeded).unwrap();

    assert_eq!(control.kept(), &expected);
    assert_eq!(control.current(), &expected);
    assert_eq!(control.change(), DisplayChange::Kept);
}

#[test]
fn a_value_that_the_display_has_now_needs_no_confirm() {
    let mut control = DisplayControl::default();
    let patch = to_window_mode(WindowMode::Windowed);

    control.apply(&patch, Confirm::default()).unwrap();

    assert_eq!(control.change(), DisplayChange::None);
}

#[test]
fn a_value_that_the_display_has_now_clears_the_result_of_the_last_change() {
    let mut control = waiting();
    control.advance(Duration::from_secs(15));
    let vsync = DisplayPatch {
        vsync: Some(false),
        ..DisplayPatch::default()
    };

    control.apply(&vsync, Confirm::default()).unwrap();
    assert_eq!(control.change(), reverted(RevertReason::Timeout));

    let patch = to_window_mode(WindowMode::Windowed);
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

    // Each step gives the window mode after it. The size and the mode stay after they are set.
    for (patch, expected) in [
        (to_mode(mode), WindowMode::Fullscreen),
        (to_size(size), WindowMode::Windowed),
        (
            to_window_mode(WindowMode::Fullscreen),
            WindowMode::Fullscreen,
        ),
        (
            to_window_mode(WindowMode::Borderless),
            WindowMode::Borderless,
        ),
        (to_mode(mode), WindowMode::Fullscreen),
        (to_window_mode(WindowMode::Windowed), WindowMode::Windowed),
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
    let other = control.monitors()[1].id.clone();
    apply(&mut control, to_mode(mode));

    control
        .apply(&to_monitor(&other), Confirm::default())
        .unwrap();

    assert!(matches!(control.change(), DisplayChange::Waiting { .. }));
    let values = control.current();
    assert_eq!(values.monitor.as_deref(), Some(other.as_str()));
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
        to_mode(mode),
        to_window_mode(WindowMode::Windowed),
        to_monitor("headless-2"),
    ] {
        apply(&mut control, patch);
    }

    assert_eq!(control.current().fullscreen_mode, Some(mode));
}

#[test]
fn the_monitor_that_the_window_is_on_changes_nothing() {
    let mut control = DisplayControl::default();
    let mode = control.modes()[2];
    let primary = control
        .monitors()
        .iter()
        .find(|monitor| monitor.primary)
        .map(|monitor| monitor.id.clone())
        .expect("a primary monitor");
    apply(&mut control, to_mode(mode));
    let before = control.current().clone();

    control
        .apply(&to_monitor(&primary), Confirm::default())
        .unwrap();

    assert_eq!(control.current(), &before);
    assert_eq!(control.kept(), &before);
}

/// Applies a patch that must fail, and gives its error text. An error changes no value.
fn refusal(mut control: DisplayControl, patch: DisplayPatch) -> String {
    let before = control.clone();
    let error = control
        .apply(&patch, Confirm::default())
        .expect_err("the display accepted the patch");
    assert_eq!(control.current(), before.current());
    assert_eq!(control.change(), before.change());
    error.to_string()
}

#[test]
fn a_target_with_no_exclusive_fullscreen_refuses_it_with_its_window_modes() {
    let mut control = DisplayControl::default();
    let mode = control.modes()[0];
    control.remove_fullscreen();
    assert!(!control.support().modes);

    let error = refusal(
        control.clone(),
        DisplayPatch {
            window_mode: Some(WindowMode::Fullscreen),
            vsync: Some(false),
            ..DisplayPatch::default()
        },
    );
    assert_eq!(
        error,
        "the display cannot use the window mode fullscreen here. It has windowed, borderless"
    );

    let error = refusal(control, to_mode(mode));
    assert_eq!(error, "the display cannot change mode here");
}

#[test]
fn a_value_that_the_display_does_not_have_is_an_error_with_the_values_that_it_has() {
    let unknown_mode = DisplayMode {
        width: 800,
        height: 600,
        refresh_rate: 60,
    };
    let empty = WindowSize {
        width: 0,
        height: 600,
    };
    let too_large = WindowSize {
        width: 16385,
        height: 600,
    };
    let size_error = "a window size must have a width and a height of 1 to 16384 pixels";
    for (patch, expected) in [
        (
            to_mode(unknown_mode),
            "the display has no mode 800 x 600 at 60 Hz. The list of modes starts with \
             1920 x 1080 at 144 Hz, 1920 x 1080 at 60 Hz, 1280 x 720 at 60 Hz",
        ),
        (
            to_monitor("DP-9"),
            "the display has no monitor \"DP-9\". It has headless-1, headless-2",
        ),
        (to_size(empty), size_error),
        (to_size(too_large), size_error),
    ] {
        assert_eq!(refusal(DisplayControl::default(), patch), expected);
    }
}

#[test]
fn values_for_two_window_modes_in_one_patch_are_an_error() {
    let mode = Some(DisplayControl::default().modes()[0]);
    let size = Some(WindowSize {
        width: 960,
        height: 540,
    });
    for (patch, expected) in [
        (
            DisplayPatch {
                mode,
                size,
                ..DisplayPatch::default()
            },
            "mode is for fullscreen and size is for a window. Use one of them",
        ),
        (
            DisplayPatch {
                mode,
                window_mode: Some(WindowMode::Windowed),
                ..DisplayPatch::default()
            },
            "mode is for the window mode fullscreen and not for windowed. Use one of them",
        ),
        (
            DisplayPatch {
                size,
                window_mode: Some(WindowMode::Fullscreen),
                ..DisplayPatch::default()
            },
            "size is for the window mode windowed and not for fullscreen. Use one of them",
        ),
    ] {
        assert_eq!(refusal(DisplayControl::default(), patch), expected);
    }
}

#[test]
fn a_window_host_refuses_each_value_that_its_target_does_not_support() {
    let mut control = DisplayControl::default();
    let mode = control.modes()[0];
    control.use_window_host(DisplaySupport {
        window_modes: vec![WindowMode::Windowed],
        modes: false,
        sizes: false,
        monitors: false,
        vsync: false,
        frame_limit: false,
    });
    assert!(control.modes().is_empty() && control.monitors().is_empty());

    let one_pixel = WindowSize {
        width: 1,
        height: 1,
    };
    let vsync = DisplayPatch {
        vsync: Some(true),
        ..DisplayPatch::default()
    };
    let frame_limit = DisplayPatch {
        frame_limit: Some(FrameLimit::NONE),
        ..DisplayPatch::default()
    };
    for (value, patch) in [
        ("mode", to_mode(mode)),
        ("size", to_size(one_pixel)),
        ("monitor", to_monitor("headless-1")),
        ("vsync", vsync),
        ("frame_limit", frame_limit),
    ] {
        assert_eq!(
            refusal(control.clone(), patch),
            format!("the display cannot change {value} here")
        );
    }
}

#[test]
fn a_confirm_takes_from_5_to_60_seconds() {
    let patch = to_window_mode(WindowMode::Borderless);
    for seconds in [5.0, 60.0] {
        let mut control = DisplayControl::default();
        control.apply(&patch, Confirm::Within { seconds }).unwrap();
        assert_eq!(
            control.change(),
            DisplayChange::Waiting {
                seconds_left: seconds
            }
        );
    }
    for seconds in [4.9, 90.0, -1.0, f32::NAN, f32::INFINITY] {
        let mut control = DisplayControl::default();
        let error = control
            .apply(&patch, Confirm::Within { seconds })
            .expect_err("the display accepted the time");
        assert!(
            error.to_string().contains("from 5 to 60 seconds"),
            "{error}"
        );
        assert_eq!(control.change(), DisplayChange::None);
    }
}

#[test]
fn a_window_host_advances_its_timer_and_the_steps_of_the_game_do_not() {
    let mut app = game();
    let control = display(&mut app);
    control.use_window_host(DisplayControl::default().support().clone());
    let patch = to_window_mode(WindowMode::Borderless);
    control.apply(&patch, Confirm::default()).unwrap();

    step(&mut app, 20);
    assert_eq!(
        display(&mut app).change(),
        DisplayChange::Waiting { seconds_left: 15.0 }
    );

    display(&mut app).advance(Duration::from_secs(15));
    assert_eq!(display(&mut app).change(), reverted(RevertReason::Timeout));
}

#[test]
fn a_window_mode_that_the_player_changed_outside_the_game_stays() {
    let mut control = DisplayControl::default();
    control.follow_window_mode(WindowMode::Borderless);
    assert_eq!(control.kept().settings.window_mode, WindowMode::Borderless);
    assert_eq!(control.kept(), control.current());

    // A change that waits still goes back to the values from before it.
    let mut control = waiting();
    control.follow_window_mode(WindowMode::Windowed);
    assert_eq!(control.current().settings.window_mode, WindowMode::Windowed);
    control.follow_window_mode(WindowMode::Fullscreen);
    control.revert();
    assert_eq!(control.current(), DisplayControl::default().current());
}

/// Values that differ from the ones of `game()`, which the player kept.
fn changed_by_the_player() -> DisplayControl {
    let mut control = DisplayControl::default();
    let patch = DisplayPatch {
        size: Some(WindowSize {
            width: 800,
            height: 600,
        }),
        monitor: Some(control.monitors()[1].id.clone()),
        vsync: Some(false),
        frame_limit: Some(FrameLimit::try_from(90).unwrap()),
        ..DisplayPatch::default()
    };
    control.apply(&patch, Confirm::NotNeeded).unwrap();
    control
}

#[test]
fn a_reset_changes_the_window_with_a_confirm_and_the_other_values_at_once() {
    let mut control = changed_by_the_player();
    let old = control.kept().clone();

    control.reset(DisplaySettings::default());

    let start = DisplayControl::default();
    assert_eq!(
        control.change(),
        DisplayChange::Waiting { seconds_left: 15.0 }
    );
    assert_eq!(control.current(), start.current());
    assert_eq!(control.kept().window_size, old.window_size);
    assert_eq!(control.kept().monitor, old.monitor);
    assert_eq!(control.kept().settings, start.kept().settings);

    control.advance(Duration::from_secs(15));
    assert_eq!(control.current().window_size, old.window_size);
    assert_eq!(control.current().monitor, old.monitor);
    assert!(control.current().settings.vsync);

    control.reset(DisplaySettings::default());
    control.confirm();
    assert_eq!(control.kept(), start.kept());
}

#[test]
fn a_reset_that_changes_no_window_value_clears_the_result_of_the_last_change() {
    let mut control = waiting();
    control.advance(Duration::from_secs(15));
    assert_eq!(control.change(), reverted(RevertReason::Timeout));

    control.reset(DisplaySettings::default());

    assert_eq!(control.change(), DisplayChange::None);
}

#[test]
fn a_reset_to_the_window_that_the_player_has_needs_no_confirm() {
    let mut control = DisplayControl::default();
    control.reset(DisplaySettings {
        vsync: false,
        ..DisplaySettings::default()
    });
    assert_eq!(control.change(), DisplayChange::None);
    assert!(!control.kept().settings.vsync);

    let mut control = waiting();
    control.reset(DisplaySettings::default());
    assert_eq!(control.change(), reverted(RevertReason::Player));
    assert_eq!(control.current(), DisplayControl::default().current());
}
