//! The size and the monitor of the window.

use phi_render::{
    Confirm, DisplayChange, DisplayPatch, DisplayValues, RevertReason, WindowMode, WindowSize,
};
use phi_test_log::log_text;
use winit::dpi::PhysicalPosition;

use super::fake_display::{FakeDisplay, DEFAULT_SIZE, HD, QHD};
use super::{to_mode, to_window_mode, with_window_mode, Game, HD_ITEM, QHD_ITEM};
use crate::video_mode::VideoMode;
use crate::window_modes::shown_window::ShownWindow;

const SMALL: WindowSize = WindowSize {
    width: 640,
    height: 360,
};
const LARGE: WindowSize = WindowSize {
    width: 1600,
    height: 900,
};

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

/// The system or the player changed the window, and the event comes.
fn change_window(game: &mut Game, size: WindowSize, monitor: usize) {
    game.system.system().window_size = size;
    game.system.system().window_monitor = monitor;
    game.window.window_changed(&mut game.display);
    game.wait(0);
}

fn window(game: &Game) -> (WindowSize, usize) {
    let system = game.system.system();
    (system.window_size, system.window_monitor)
}

#[test]
fn a_patch_with_a_size_changes_the_window_and_a_revert_gives_the_old_size() {
    let mut game = Game::start(WindowMode::Windowed);
    assert!(game.display.support().sizes);

    game.apply(to_size(SMALL));
    assert_eq!(window(&game).0, SMALL);
    game.wait(15_000);
    assert_eq!(window(&game).0, DEFAULT_SIZE);

    game.keep(to_size(LARGE));
    assert_eq!(game.display.kept().window_size, Some(LARGE));
}

#[test]
fn a_player_who_leaves_fullscreen_gets_the_old_window_size() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_size(SMALL));
    game.keep(to_mode(HD_ITEM));
    // Some window managers do not give the old size back.
    game.system.system().window_size = LARGE;

    game.keep(to_window_mode(WindowMode::Windowed));

    assert_eq!(window(&game).0, SMALL);
}

#[test]
fn a_monitor_patch_moves_the_window_to_its_middle_and_a_revert_moves_it_back() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_size(SMALL));
    assert!(game.display.support().monitors);

    game.apply(to_monitor("DP-2"));
    let middle = PhysicalPosition::new(2560 + (1280 - 640) / 2, (720 - 360) / 2);
    assert_eq!(game.system.system().position, Some(middle));
    game.wait(15_000);

    assert_eq!(window(&game), (SMALL, 0));
}

#[test]
fn a_monitor_patch_moves_borderless_fullscreen() {
    let mut game = Game::start(WindowMode::Borderless);

    game.keep(to_monitor("DP-2"));

    assert_eq!(window(&game).1, 1);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Borderless));
}

#[test]
fn exclusive_fullscreen_uses_the_current_mode_of_the_new_monitor() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));

    game.keep(to_monitor("DP-2"));

    assert_eq!(window(&game).1, 1);
    assert_eq!(game.system.sizes(), [QHD.size(), HD.size()]);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(HD)));
    assert_eq!(game.display.kept().fullscreen_mode, None);
}

#[test]
fn the_values_follow_a_player_who_moves_and_resizes_the_window() {
    let mut game = Game::start(WindowMode::Windowed);
    game.wait(1000);

    change_window(&mut game, LARGE, 1);

    for values in [game.display.current(), game.display.kept()] {
        assert_eq!(values.window_size, Some(LARGE));
        assert_eq!(values.monitor.as_deref(), Some("DP-2"));
    }
    assert_eq!(game.display.change(), DisplayChange::None);
    assert_eq!(game.system.system().position, None, "the player moved it");
}

/// The window manager can place a new window and change its size some time after a change of
/// the host.
#[test]
fn a_late_change_of_the_system_is_not_a_choice_of_the_player() {
    let mut game = Game::start(WindowMode::Windowed);
    change_window(&mut game, LARGE, 1);
    assert_eq!(game.display.kept().window_size, None);
    assert_eq!(game.display.kept().monitor, None);

    game.apply(to_size(SMALL));
    game.wait(999);
    change_window(&mut game, LARGE, 1);
    assert_eq!(game.display.current().window_size, Some(SMALL));
}

#[test]
fn the_size_of_fullscreen_and_of_a_minimized_window_is_not_a_window_size() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    change_window(&mut game, LARGE, 0);
    assert_eq!(game.display.kept().window_size, None);

    game.keep(to_window_mode(WindowMode::Windowed));
    game.wait(1000);
    game.system.system().is_minimized = true;
    change_window(&mut game, LARGE, 1);

    assert_eq!(game.display.kept().window_size, None);
    assert_eq!(game.display.kept().monitor, None);
}

#[test]
fn a_start_uses_the_saved_mode_on_the_saved_monitor() {
    let system = FakeDisplay::new();
    system.system().window_monitor = 1;
    let saved = DisplayValues {
        fullscreen_mode: Some(HD_ITEM),
        monitor: Some("DP-1".to_owned()),
        ..with_window_mode(WindowMode::Fullscreen)
    };

    let game = Game::start_with(system, saved.clone(), WindowMode::Borderless);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(HD)));
    assert_eq!(game.system.sizes(), [HD.size(), HD.size()]);
    assert_eq!(window(&game).1, 0);
    assert_eq!(game.display.current(), &saved);
}

#[test]
fn a_saved_mode_that_is_not_there_starts_at_the_current_mode() {
    let system = FakeDisplay::new();
    system.system().modes.retain(|mode| *mode != HD);
    let saved = DisplayValues {
        fullscreen_mode: Some(HD_ITEM),
        monitor: Some("HDMI-1".to_owned()),
        ..with_window_mode(WindowMode::Fullscreen)
    };

    let log = log_text(|| {
        let game = Game::start_with(system, saved.clone(), WindowMode::Borderless);

        assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(QHD)));
        assert_eq!(game.display.kept(), &saved);
        assert_eq!(game.display.change(), DisplayChange::None);
    });

    assert!(log.contains("cannot use the saved monitor"), "{log}");
    assert!(log.contains("cannot use the saved video mode"), "{log}");
}

/// The window opens as borderless on the saved monitor, and it was never a window there.
#[test]
fn a_window_after_a_start_in_fullscreen_has_the_saved_size_on_the_saved_monitor() {
    let system = FakeDisplay::new();
    system.system().window_monitor = 1;
    let saved = DisplayValues {
        window_size: Some(SMALL),
        monitor: Some("DP-2".to_owned()),
        ..with_window_mode(WindowMode::Borderless)
    };
    let mut game = Game::start_with(system, saved, WindowMode::Borderless);
    assert_eq!(game.system.last_shown(), None, "the window opened so");
    // The system puts the window on its first monitor when it leaves fullscreen.
    game.system.system().leaves_fullscreen_to = Some(0);

    game.keep(to_window_mode(WindowMode::Windowed));

    assert_eq!(window(&game), (SMALL, 1));
}

/// A tool can ask for a monitor that goes away before the next frame.
#[test]
fn a_monitor_that_is_gone_is_the_monitor_of_the_window() {
    let mut game = Game::start(WindowMode::Windowed);
    let patch = to_monitor("DP-2");
    game.display.apply(&patch, Confirm::default()).unwrap();
    game.system.system().monitors.pop();

    game.wait(0);

    assert_eq!(window(&game).1, 0);
    assert_eq!(game.system.system().position, None);
    game.wait(15_000);
    assert_eq!(
        game.display.change(),
        DisplayChange::Reverted {
            reason: RevertReason::Timeout
        }
    );
    assert_eq!(game.display.modes(), [QHD_ITEM, HD_ITEM]);
}

/// Wayland gives no list, but borderless fullscreen can open on the saved monitor there.
#[test]
fn a_system_with_no_list_of_monitors_does_not_report_a_missing_monitor() {
    let system = FakeDisplay::new();
    system.system().has_fullscreen = false;
    let saved = DisplayValues {
        monitor: Some("DP-2".to_owned()),
        ..with_window_mode(WindowMode::Borderless)
    };

    let log = log_text(|| {
        let game = Game::start_with(system, saved.clone(), WindowMode::Borderless);
        assert_eq!(game.display.current(), &saved);
    });

    assert!(!log.contains("saved monitor"), "{log}");
}

/// The system moves the window when its monitor is gone, and can send the new size later.
#[test]
fn a_monitor_that_goes_away_does_not_change_the_choice_of_the_player() {
    let mut game = Game::start(WindowMode::Windowed);
    game.wait(1000);
    change_window(&mut game, LARGE, 1);
    let choice = game.display.kept().clone();

    game.system.system().monitors.pop();
    change_window(&mut game, LARGE, 0);
    game.wait(900);
    change_window(&mut game, SMALL, 0);
    assert_eq!(game.display.kept(), &choice);

    game.wait(1000);
    change_window(&mut game, DEFAULT_SIZE, 0);
    assert_eq!(game.display.kept().window_size, Some(DEFAULT_SIZE));
    assert_eq!(game.display.kept().monitor.as_deref(), Some("DP-2"));
}

/// The player moved the window to the second monitor. This monitor went away and came back, and
/// the window is on the first one.
fn game_after_a_monitor_came_back() -> Game {
    let mut game = Game::start(WindowMode::Windowed);
    game.wait(1000);
    change_window(&mut game, LARGE, 1);
    let monitor = game.system.system().monitors.pop().unwrap();
    change_window(&mut game, LARGE, 0);
    assert_eq!(game.display.current().monitor, None);
    game.system.system().monitors.push(monitor);
    game.window.read_monitors(&mut game.display);
    game
}

#[test]
fn a_new_size_does_not_move_the_window_to_a_monitor_that_came_back() {
    let mut game = game_after_a_monitor_came_back();

    game.keep(to_size(SMALL));

    assert_eq!(window(&game), (SMALL, 0));
    assert_eq!(game.display.kept().monitor.as_deref(), Some("DP-2"));
}

#[test]
fn the_player_can_select_each_monitor_after_one_came_back() {
    let mut game = game_after_a_monitor_came_back();
    game.keep(DisplayPatch {
        monitor: Some("DP-1".to_owned()),
        ..to_size(SMALL)
    });
    assert_eq!(window(&game), (SMALL, 0));
    assert_eq!(game.display.kept().monitor.as_deref(), Some("DP-1"));

    let mut game = game_after_a_monitor_came_back();
    game.keep(to_monitor("DP-2"));
    assert_eq!(window(&game), (LARGE, 1));
    assert_eq!(game.display.current().monitor.as_deref(), Some("DP-2"));
}

/// winit on X11 does not tell that the window manager made the window fullscreen.
#[test]
fn a_window_that_covers_its_monitor_has_no_window_size() {
    let mut game = Game::start(WindowMode::Windowed);
    game.wait(1000);
    change_window(&mut game, SMALL, 0);

    let monitor = WindowSize {
        width: QHD_ITEM.width,
        height: QHD_ITEM.height,
    };
    change_window(&mut game, monitor, 0);
    assert_eq!(game.display.kept().window_size, Some(SMALL));

    change_window(&mut game, LARGE, 0);
    assert_eq!(game.display.kept().window_size, Some(LARGE));
}

/// The settings file cannot have such a size, and then it loses all settings.
#[test]
fn a_window_over_many_monitors_has_no_window_size() {
    let mut game = Game::start(WindowMode::Windowed);
    game.wait(1000);
    change_window(&mut game, SMALL, 0);

    let too_wide = WindowSize {
        width: WindowSize::MAX_SIDE + 1,
        height: 900,
    };
    change_window(&mut game, too_wide, 0);

    assert_eq!(game.display.kept().window_size, Some(SMALL));
}

#[test]
fn a_maximized_window_keeps_the_last_window_size() {
    let mut game = Game::start(WindowMode::Windowed);
    game.wait(1000);
    change_window(&mut game, SMALL, 0);

    game.system.system().is_maximized = true;
    change_window(&mut game, LARGE, 1);

    assert_eq!(game.display.kept().window_size, Some(SMALL));
    assert_eq!(game.display.kept().monitor.as_deref(), Some("DP-2"));
}

/// A game on the first monitor. The second one has the scale 1.5.
fn game_with_two_scales() -> Game {
    let system = FakeDisplay::new();
    system.system().monitors[1].scale = 1.5;
    Game::start_on(system, WindowMode::Windowed)
}

#[test]
fn a_move_to_a_monitor_with_another_scale_keeps_the_size_of_the_player() {
    let mut game = game_with_two_scales();
    game.keep(to_size(SMALL));

    game.keep(to_monitor("DP-2"));

    assert_eq!(window(&game), (SMALL, 1));
}

/// Then winit keeps the logical size of the window.
#[test]
fn a_new_scale_that_is_not_of_a_change_of_the_host_gets_no_size() {
    let mut game = game_with_two_scales();
    game.keep(to_size(SMALL));
    assert_eq!(game.window.size_at_new_scale(1.5, game.now()), None);

    game.apply(to_window_mode(WindowMode::Borderless));
    assert_eq!(game.window.size_at_new_scale(1.5, game.now()), None);
}

#[test]
fn a_window_with_no_size_of_the_player_is_in_the_middle_of_a_monitor_with_another_scale() {
    let mut game = game_with_two_scales();
    game.system.system().monitors[1].size = QHD.size();

    game.keep(to_monitor("DP-2"));

    // DEFAULT_SIZE at the scale 1.5.
    let size = WindowSize {
        width: 1920,
        height: 1200,
    };
    assert_eq!(window(&game), (size, 1));
    let middle = PhysicalPosition::new(2560 + (2560 - 1920) / 2, (1440 - 1200) / 2);
    assert_eq!(game.system.system().position, Some(middle));
}
