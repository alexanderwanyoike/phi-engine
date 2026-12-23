//! The display values that the player saved, in a game with a window. The tests give the lists
//! that a window host reads from the system.

use phi_render::{
    Confirm, DisplayControl, DisplayMode, DisplayMonitor, DisplayPatch, DisplaySettings,
    DisplaySupport, DisplayValues, MonitorLists, WindowMode, WindowSize,
};

const QHD: DisplayMode = mode(2560, 1440);
const HD: DisplayMode = mode(1280, 720);
const SMALL: WindowSize = WindowSize {
    width: 640,
    height: 360,
};
const LARGE: WindowSize = WindowSize {
    width: 1600,
    height: 900,
};

const fn mode(width: u32, height: u32) -> DisplayMode {
    DisplayMode {
        width,
        height,
        refresh_rate: 60,
    }
}

fn saved(window_mode: WindowMode) -> DisplayValues {
    DisplayValues {
        window_size: Some(SMALL),
        fullscreen_mode: Some(HD),
        monitor: Some("DP-2".to_owned()),
        ..DisplayValues::from(DisplaySettings {
            window_mode,
            ..DisplaySettings::default()
        })
    }
}

fn lists(monitors: &[&str], modes: &[DisplayMode]) -> MonitorLists {
    MonitorLists {
        monitors: monitors
            .iter()
            .map(|id| DisplayMonitor {
                id: (*id).to_owned(),
                width: QHD.width,
                height: QHD.height,
                primary: *id == "DP-1",
            })
            .collect(),
        window_monitor: Some("DP-1".to_owned()),
        modes: modes.to_vec(),
    }
}

/// A window that starts with the saved values.
fn start(window_mode: WindowMode, lists: MonitorLists) -> DisplayControl {
    let mut control = DisplayControl::new(saved(window_mode));
    show(&mut control, lists);
    control
}

fn show(control: &mut DisplayControl, lists: MonitorLists) {
    control.use_window_host(DisplaySupport {
        window_modes: vec![
            WindowMode::Windowed,
            WindowMode::Borderless,
            WindowMode::Fullscreen,
        ],
        modes: false,
        sizes: true,
        monitors: true,
        vsync: true,
        frame_limit: true,
    });
    control.show_start_monitors(lists);
}

fn both_monitors() -> MonitorLists {
    lists(&["DP-1", "DP-2"], &[QHD, HD])
}

fn apply(control: &mut DisplayControl, patch: &DisplayPatch) {
    control.apply(patch, Confirm::default()).unwrap();
}

fn to_window_mode(window_mode: WindowMode) -> DisplayPatch {
    DisplayPatch {
        window_mode: Some(window_mode),
        ..DisplayPatch::default()
    }
}

#[test]
fn a_start_uses_the_saved_values_that_are_there() {
    let control = start(WindowMode::Fullscreen, both_monitors());

    assert_eq!(control.current(), &saved(WindowMode::Fullscreen));
    assert_eq!(control.kept(), &saved(WindowMode::Fullscreen));
}

#[test]
fn a_start_does_not_use_a_saved_monitor_or_mode_that_is_not_there() {
    let control = start(WindowMode::Fullscreen, lists(&["DP-1"], &[QHD]));

    let current = control.current();
    assert_eq!(current.fullscreen_mode, None);
    assert_eq!(current.monitor, None);
    assert_eq!(current.window_size, Some(SMALL));
    assert_eq!(control.kept(), &saved(WindowMode::Fullscreen));
}

#[test]
fn a_revert_does_not_use_a_mode_that_was_not_there_at_the_start() {
    let mut control = start(WindowMode::Fullscreen, lists(&["DP-1"], &[QHD]));
    apply(&mut control, &to_window_mode(WindowMode::Windowed));

    control.revert();

    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Fullscreen
    );
    assert_eq!(control.current().fullscreen_mode, None);
}

#[test]
fn a_later_change_of_the_lists_does_not_change_the_current_values() {
    let mut control = start(WindowMode::Fullscreen, both_monitors());

    // The window goes to a different monitor for a moment.
    control.show_monitors(lists(&["DP-1", "DP-2"], &[QHD]));

    assert_eq!(control.current().fullscreen_mode, Some(HD));
}

#[test]
fn a_monitor_that_goes_away_is_not_a_current_value_until_the_player_selects_it_again() {
    let mut control = start(WindowMode::Windowed, both_monitors());

    control.show_monitors(lists(&["DP-1"], &[QHD, HD]));
    control.show_monitors(both_monitors());

    assert_eq!(control.current().monitor, None);
    assert_eq!(control.kept(), &saved(WindowMode::Windowed));

    let to_monitor = DisplayPatch {
        monitor: Some("DP-2".to_owned()),
        ..DisplayPatch::default()
    };
    apply(&mut control, &to_monitor);
    assert_eq!(control.current().monitor.as_deref(), Some("DP-2"));
}

/// The saved monitor DP-2 is also not there.
#[test]
fn a_monitor_that_goes_away_in_a_wait_does_not_bring_back_a_different_one_that_is_missing() {
    let mut control = start(WindowMode::Windowed, lists(&["DP-1", "DP-3"], &[QHD, HD]));
    apply(&mut control, &to_window_mode(WindowMode::Borderless));
    control.follow_monitor("DP-3");

    control.show_monitors(lists(&["DP-1"], &[QHD, HD]));
    assert_eq!(control.current().monitor, None);
    control.revert();

    assert_eq!(control.current().monitor, None);
}

#[test]
fn a_size_and_a_monitor_of_the_player_are_kept_values() {
    let mut control = start(WindowMode::Windowed, both_monitors());

    control.follow_window_size(LARGE);
    control.follow_monitor("DP-1");

    for values in [control.current(), control.kept()] {
        assert_eq!(values.window_size, Some(LARGE));
        assert_eq!(values.monitor.as_deref(), Some("DP-1"));
    }
}

#[test]
fn a_size_of_the_player_during_a_wait_needs_the_confirm_too() {
    let mut control = start(WindowMode::Fullscreen, both_monitors());
    apply(&mut control, &to_window_mode(WindowMode::Windowed));

    control.follow_window_size(LARGE);

    assert_eq!(control.current().window_size, Some(LARGE));
    assert_eq!(control.kept().window_size, Some(SMALL));
    control.confirm();
    assert_eq!(control.kept().window_size, Some(LARGE));
}

#[test]
fn a_blocked_mode_stays_saved_and_the_window_is_borderless() {
    let mut control = start(WindowMode::Fullscreen, both_monitors());

    control.block_saved_fullscreen();

    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Borderless
    );
    assert_eq!(control.kept(), &saved(WindowMode::Fullscreen));
    apply(&mut control, &to_window_mode(WindowMode::Windowed));
    control.revert();
    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Borderless,
        "a revert must not go to the blocked mode"
    );
}

#[test]
fn a_player_can_go_to_the_blocked_mode_again() {
    let mut control = start(WindowMode::Fullscreen, both_monitors());
    control.block_saved_fullscreen();

    apply(&mut control, &to_window_mode(WindowMode::Fullscreen));

    assert_eq!(control.current(), &saved(WindowMode::Fullscreen));
    control.confirm();
    control.allow_saved_fullscreen();
    apply(&mut control, &to_window_mode(WindowMode::Windowed));
    control.revert();
    assert_eq!(control.current(), &saved(WindowMode::Fullscreen));
}

/// An agent can keep a mode before the system answers.
#[test]
fn a_refusal_does_not_go_back_to_the_blocked_mode() {
    let mut control = start(WindowMode::Fullscreen, both_monitors());
    control.block_saved_fullscreen();
    let patch = DisplayPatch {
        mode: Some(QHD),
        ..DisplayPatch::default()
    };
    control.apply(&patch, Confirm::NotNeeded).unwrap();

    control.mode_refused();

    assert_eq!(control.kept(), &saved(WindowMode::Fullscreen));
    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Borderless
    );
}

#[test]
fn a_monitor_that_was_not_there_at_the_start_is_there_when_the_player_moves_the_window_to_it() {
    let mut control = start(WindowMode::Windowed, lists(&["DP-1"], &[QHD]));

    control.show_monitors(both_monitors());
    control.follow_monitor("DP-2");
    apply(&mut control, &to_window_mode(WindowMode::Borderless));

    assert_eq!(control.current().monitor.as_deref(), Some("DP-2"));
}

#[test]
fn a_revert_does_not_use_a_missing_value_after_the_player_tried_a_different_one() {
    let to_hd = DisplayPatch {
        mode: Some(HD),
        ..DisplayPatch::default()
    };
    let mut control = DisplayControl::new(DisplayValues {
        fullscreen_mode: Some(mode(3840, 2160)),
        ..saved(WindowMode::Fullscreen)
    });
    show(&mut control, lists(&["DP-1", "DP-3"], &[QHD, HD]));

    apply(&mut control, &to_hd);
    control.follow_monitor("DP-3");
    control.revert();

    assert_eq!(control.current().fullscreen_mode, None);
    assert_eq!(control.current().monitor, None);
    assert_eq!(control.kept().monitor.as_deref(), Some("DP-2"));
}
