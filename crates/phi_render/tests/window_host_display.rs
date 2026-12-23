//! The display of a game with a window. The tests give the lists that a window host reads from
//! the system, so no test needs a window.

use phi_render::{
    Confirm, DisplayChange, DisplayControl, DisplayMode, DisplayMonitor, DisplayPatch,
    DisplaySettings, DisplaySupport, FrameLimit, MonitorLists, RevertReason, WindowMode,
};

const REFUSED: DisplayChange = DisplayChange::Reverted {
    reason: RevertReason::Refused,
};

const fn mode(width: u32, height: u32) -> DisplayMode {
    DisplayMode {
        width,
        height,
        refresh_rate: 60,
    }
}

const QHD: DisplayMode = mode(2560, 1440);
const HD: DisplayMode = mode(1280, 720);

fn support(window_modes: &[WindowMode]) -> DisplaySupport {
    DisplaySupport {
        window_modes: window_modes.to_vec(),
        modes: false,
        sizes: false,
        monitors: false,
        vsync: true,
        frame_limit: true,
    }
}

fn lists(modes: &[DisplayMode]) -> MonitorLists {
    MonitorLists {
        monitors: ["DP-1", "DP-2"]
            .map(|id| DisplayMonitor {
                id: id.to_owned(),
                width: QHD.width,
                height: QHD.height,
                primary: id == "DP-1",
            })
            .to_vec(),
        window_monitor: Some("DP-2".to_owned()),
        modes: modes.to_vec(),
    }
}

/// A game that starts in this window mode, on a system with exclusive fullscreen.
fn window(window_mode: WindowMode) -> DisplayControl {
    let mut control = start(window_mode);
    control.use_window_host(support(&[
        WindowMode::Windowed,
        WindowMode::Borderless,
        WindowMode::Fullscreen,
    ]));
    control.show_monitors(lists(&[QHD, HD]));
    control
}

/// The same on a system with no exclusive fullscreen, as Wayland.
fn window_without_fullscreen(window_mode: WindowMode) -> DisplayControl {
    let mut control = start(window_mode);
    control.use_window_host(support(&[WindowMode::Windowed, WindowMode::Borderless]));
    control
}

fn start(window_mode: WindowMode) -> DisplayControl {
    DisplayControl::new(DisplaySettings {
        window_mode,
        ..DisplaySettings::default()
    })
}

fn to_mode(mode: DisplayMode) -> DisplayPatch {
    DisplayPatch {
        mode: Some(mode),
        ..DisplayPatch::default()
    }
}

fn to_window_mode(window_mode: WindowMode) -> DisplayPatch {
    DisplayPatch {
        window_mode: Some(window_mode),
        ..DisplayPatch::default()
    }
}

/// The window mode that the display uses now, and the one that the player kept.
fn window_modes(control: &DisplayControl) -> (WindowMode, WindowMode) {
    let values = [control.current(), control.kept()];
    let [current, kept] = values.map(|values| values.settings.window_mode);
    (current, kept)
}

#[test]
fn the_lists_of_the_host_are_the_values_that_a_patch_can_use() {
    let mut control = window(WindowMode::Windowed);

    assert!(control.support().modes);
    assert_eq!(control.modes(), [QHD, HD]);
    assert_eq!(control.monitors().len(), 2);
    control.apply(&to_mode(HD), Confirm::default()).unwrap();
    assert_eq!(control.current().fullscreen_mode, Some(HD));

    control.show_monitors(lists(&[]));
    assert!(!control.support().modes, "the list has no mode");
}

#[test]
fn a_patch_with_the_monitor_of_the_window_changes_nothing() {
    let mut control = start(WindowMode::Windowed);
    control.use_window_host(DisplaySupport {
        monitors: true,
        ..support(&[WindowMode::Windowed])
    });
    control.show_monitors(lists(&[]));
    let to_monitor = |id: &str| DisplayPatch {
        monitor: Some(id.to_owned()),
        ..DisplayPatch::default()
    };

    control
        .apply(&to_monitor("DP-2"), Confirm::default())
        .unwrap();
    assert_eq!(control.change(), DisplayChange::None);
    assert_eq!(control.current().monitor, None);

    control
        .apply(&to_monitor("DP-1"), Confirm::default())
        .unwrap();
    assert_eq!(control.current().monitor.as_deref(), Some("DP-1"));
}

/// For example, the player moved the window to a monitor that does not have the mode.
#[test]
fn fullscreen_uses_the_mode_of_the_desktop_if_the_kept_mode_is_gone() {
    let mut control = window(WindowMode::Windowed);
    control.apply(&to_mode(HD), Confirm::NotNeeded).unwrap();
    let to_window = to_window_mode(WindowMode::Windowed);
    control.apply(&to_window, Confirm::NotNeeded).unwrap();
    assert_eq!(control.current().fullscreen_mode, Some(HD));
    control.show_monitors(lists(&[QHD]));

    let to_fullscreen = to_window_mode(WindowMode::Fullscreen);
    control.apply(&to_fullscreen, Confirm::default()).unwrap();

    assert_eq!(control.current().fullscreen_mode, None);
    control.revert();
    assert_eq!(control.kept().fullscreen_mode, Some(HD));
}

#[test]
fn a_mode_that_the_system_refuses_gives_the_old_window_back() {
    let mut control = window(WindowMode::Windowed);
    control.apply(&to_mode(HD), Confirm::default()).unwrap();

    control.mode_refused();

    assert_eq!(control.change(), REFUSED);
    assert_eq!(control.current().fullscreen_mode, None);
    assert_eq!(
        window_modes(&control),
        (WindowMode::Windowed, WindowMode::Windowed)
    );
}

/// The system can answer after the player or an agent kept the mode.
#[test]
fn a_kept_mode_that_the_system_refuses_is_not_kept() {
    let vsync_off = DisplayPatch {
        vsync: Some(false),
        frame_limit: Some(FrameLimit::try_from(60).unwrap()),
        ..DisplayPatch::default()
    };
    let keep: [fn(&mut DisplayControl); 2] = [
        |control| control.apply(&to_mode(HD), Confirm::NotNeeded).unwrap(),
        |control| {
            control.apply(&to_mode(HD), Confirm::default()).unwrap();
            control.confirm();
        },
    ];
    for keep in keep {
        let mut control = window(WindowMode::Borderless);
        keep(&mut control);
        control.apply(&vsync_off, Confirm::default()).unwrap();

        control.mode_refused();

        assert_eq!(control.change(), REFUSED);
        assert_eq!(control.kept(), control.current());
        assert_eq!(control.kept().fullscreen_mode, None);
        assert_eq!(
            window_modes(&control),
            (WindowMode::Borderless, WindowMode::Borderless)
        );
        // The other values have no part in the refusal.
        assert!(!control.kept().settings.vsync);
        assert_eq!(
            control.kept().settings.frame_limit,
            FrameLimit::try_from(60).unwrap()
        );
    }
}

/// An old mode that stops working must not end the game or change the choice of the player.
#[test]
fn a_mode_with_no_older_values_gives_borderless_and_stays_kept() {
    let mut control = window(WindowMode::Fullscreen);

    control.mode_refused();

    assert_eq!(control.change(), REFUSED);
    assert_eq!(
        window_modes(&control),
        (WindowMode::Borderless, WindowMode::Fullscreen)
    );
    // A second try is a change that waits.
    control
        .apply(&to_window_mode(WindowMode::Fullscreen), Confirm::default())
        .unwrap();
    assert_eq!(
        control.change(),
        DisplayChange::Waiting { seconds_left: 15.0 }
    );
}

#[test]
fn a_game_with_fullscreen_is_borderless_where_the_system_has_no_fullscreen() {
    let mut control = window_without_fullscreen(WindowMode::Fullscreen);

    assert_eq!(control.change(), DisplayChange::None);
    assert_eq!(
        window_modes(&control),
        (WindowMode::Borderless, WindowMode::Fullscreen)
    );

    // The way back from a window uses the same rule.
    control
        .apply(&to_window_mode(WindowMode::Windowed), Confirm::default())
        .unwrap();
    control.revert();
    assert_eq!(
        window_modes(&control),
        (WindowMode::Borderless, WindowMode::Fullscreen)
    );
}

#[test]
fn a_player_who_selects_borderless_there_keeps_it_with_no_wait() {
    for confirm in [Confirm::default(), Confirm::NotNeeded] {
        let mut control = window_without_fullscreen(WindowMode::Fullscreen);

        control
            .apply(&to_window_mode(WindowMode::Borderless), confirm)
            .unwrap();

        assert_eq!(control.change(), DisplayChange::None);
        assert_eq!(
            window_modes(&control),
            (WindowMode::Borderless, WindowMode::Borderless)
        );
    }
}

/// `phi.toml` has fullscreen, so the player keeps fullscreen after a reset. The window is
/// borderless before and after it.
#[test]
fn a_reset_there_keeps_the_window_mode_of_the_game() {
    let settings = DisplaySettings {
        window_mode: WindowMode::Fullscreen,
        ..DisplaySettings::default()
    };
    let mut control = window_without_fullscreen(WindowMode::Windowed);

    control.reset(settings);
    assert_eq!(
        control.current().settings.window_mode,
        WindowMode::Borderless
    );
    control.confirm();

    assert_eq!(
        window_modes(&control),
        (WindowMode::Borderless, WindowMode::Fullscreen)
    );
}

#[test]
fn the_window_monitor_is_an_item_of_the_monitor_list_or_none() {
    let mut control = window(WindowMode::Windowed);
    assert_eq!(control.window_monitor(), Some("DP-2"));

    // The system reads the monitor of the window apart from the list, so a monitor that went
    // away a moment ago can be the one of the window.
    control.show_monitors(MonitorLists {
        window_monitor: Some("DP-3".to_owned()),
        ..lists(&[QHD])
    });
    assert_eq!(control.window_monitor(), None);

    assert_eq!(
        window_without_fullscreen(WindowMode::Windowed).window_monitor(),
        None
    );
}
