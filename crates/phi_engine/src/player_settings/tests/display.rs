//! The size of the window, the fullscreen mode and the monitor in the settings file.

use phi_core::App;
use phi_render::{
    Confirm, DisplayControl, DisplayMode, DisplayPatch, DisplayValues, WindowMode, WindowSize,
};

use super::game::{save, settings_file, write_settings_file, Game};

const HD: DisplayMode = DisplayMode {
    width: 1280,
    height: 720,
    refresh_rate: 60,
};
const SIZE: WindowSize = WindowSize {
    width: 1600,
    height: 900,
};

fn control(app: &mut App) -> &mut DisplayControl {
    app.world.resource_or_default()
}

fn keep(app: &mut App, patch: &DisplayPatch) {
    control(app).apply(patch, Confirm::NotNeeded).unwrap();
}

fn to_size() -> DisplayPatch {
    DisplayPatch {
        size: Some(SIZE),
        ..DisplayPatch::default()
    }
}

fn to_monitor() -> DisplayPatch {
    DisplayPatch {
        monitor: Some("headless-2".to_owned()),
        ..DisplayPatch::default()
    }
}

fn to_mode() -> DisplayPatch {
    DisplayPatch {
        mode: Some(HD),
        ..DisplayPatch::default()
    }
}

#[test]
fn the_next_start_has_the_window_size_the_fullscreen_mode_and_the_monitor() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    for patch in [to_size(), to_monitor(), to_mode()] {
        keep(&mut app, &patch);
    }
    save(&mut app);

    let mut app = Game::new(folder.path()).start();

    let display = control(&mut app);
    let saved = DisplayValues {
        window_size: Some(SIZE),
        fullscreen_mode: Some(HD),
        monitor: Some("headless-2".to_owned()),
        ..display.current().clone()
    };
    assert_eq!(display.current(), &saved);
    assert_eq!(display.kept(), &saved);
    assert_eq!(saved.settings.window_mode, WindowMode::Fullscreen);
}

#[test]
fn a_save_during_a_wait_writes_the_old_mode_and_size() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    keep(&mut app, &to_size());
    let display = control(&mut app);
    display.apply(&to_mode(), Confirm::default()).unwrap();

    save(&mut app);

    let mut app = Game::new(folder.path()).start();
    let kept = control(&mut app).kept();
    assert_eq!(kept.settings.window_mode, WindowMode::Windowed);
    assert_eq!(kept.window_size, Some(SIZE));
    assert_eq!(kept.fullscreen_mode, None);
}

#[test]
fn a_save_during_a_wait_writes_the_old_size_and_monitor() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    keep(&mut app, &to_size());
    let small = WindowSize {
        width: 640,
        height: 360,
    };
    let patch = DisplayPatch {
        size: Some(small),
        ..to_monitor()
    };
    let display = control(&mut app);
    display.apply(&patch, Confirm::default()).unwrap();
    assert_eq!(display.current().window_size, Some(small));
    assert!(display.current().monitor.is_some());

    save(&mut app);

    let mut app = Game::new(folder.path()).start();
    let kept = control(&mut app).kept();
    assert_eq!(kept.window_size, Some(SIZE));
    assert_eq!(kept.monitor, None);
}

/// The guard of the start blocks the saved mode.
#[test]
fn a_save_while_the_saved_mode_is_blocked_keeps_the_mode() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    keep(&mut app, &to_mode());
    save(&mut app);
    let mut app = Game::new(folder.path()).start();
    let display = control(&mut app);
    display.block_saved_fullscreen();
    let window_mode = display.current().settings.window_mode;
    assert_eq!(window_mode, WindowMode::Borderless);

    save(&mut app);

    let mut app = Game::new(folder.path()).start();
    let current = control(&mut app).current();
    assert_eq!(current.settings.window_mode, WindowMode::Fullscreen);
    assert_eq!(current.fullscreen_mode, Some(HD));
}

#[test]
fn a_saved_mode_and_monitor_that_are_not_there_do_not_stop_the_start_and_stay_saved() {
    let folder = tempfile::tempdir().unwrap();
    let file = "[display]\nwindow_mode = 'fullscreen'\nmonitor = 'DP-9'\n\
                fullscreen_mode = { width = 5120, height = 2880, refresh_rate = 60 }\n";
    write_settings_file(folder.path(), file);

    let mut app = Game::new(folder.path()).start();

    let current = control(&mut app).current();
    assert_eq!(current.settings.window_mode, WindowMode::Fullscreen);
    assert_eq!(current.fullscreen_mode, None);
    assert_eq!(current.monitor, None);
    // The monitor can be there again at the next start.
    save(&mut app);
    let file = settings_file(folder.path());
    assert!(file.contains("monitor = \"DP-9\""), "{file}");
    assert!(file.contains("width = 5120"), "{file}");
}

#[test]
fn a_value_that_the_player_does_not_have_is_not_in_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();

    save(&mut app);

    let file = settings_file(folder.path());
    for name in ["window_size", "fullscreen_mode", "monitor"] {
        assert!(!file.contains(name), "{file}");
    }
}

/// winit on X11 ends the game for a width or a height of more than 65535 pixels.
#[test]
fn a_file_with_a_window_size_that_no_window_can_have_is_damaged() {
    for size in ["width = 0, height = 900", "width = 1600, height = 70000"] {
        let folder = tempfile::tempdir().unwrap();
        let file = format!("[display]\nwindow_size = {{ {size} }}\n");
        write_settings_file(folder.path(), &file);

        let mut app = Game::new(folder.path()).start();

        assert_eq!(control(&mut app).current().window_size, None, "{size}");
        save(&mut app);
        assert!(folder.path().join("settings.bad.toml").exists());
    }
}
