//! A saved video mode that ends the game at one start does not end it at the next one.

use std::fs;
use std::path::Path;

use phi_render::{DisplayMode, DisplayValues, WindowMode};
use phi_storage::{Storage, StorageTarget};

use super::fake_display::{FakeDisplay, HD, QHD};
use super::{to_mode, to_window_mode, with_window_mode, Game, HD_ITEM, QHD_ITEM};
use crate::window_modes::shown_window::ShownWindow;
use crate::window_modes::start_guard::StartGuard;

const FILE: &str = "fullscreen-start.toml";

fn saved(mode: DisplayMode) -> DisplayValues {
    DisplayValues {
        fullscreen_mode: Some(mode),
        ..with_window_mode(WindowMode::Fullscreen)
    }
}

/// A game that saved this mode in an earlier run. Its settings are in the folder.
fn start(folder: &Path, system: FakeDisplay, values: DisplayValues) -> Game {
    let path = folder.to_owned();
    let store = Storage::open(StorageTarget::GameFolder { path }, "game");
    let guard = StartGuard::new(store.side_file(StartGuard::FILE));
    Game::start_guarded(system, values, WindowMode::Borderless, guard)
}

/// A start that the system or a person ended before the monitor had the mode.
fn killed_start(folder: &Path) {
    let system = FakeDisplay::new();
    system.system().ignores_changes = true;
    let game = start(folder, system, saved(HD_ITEM));
    assert!(folder.join(FILE).exists());
    drop(game);
}

#[test]
fn the_disk_has_the_mode_and_the_monitor_until_the_real_mode_is_correct() {
    let folder = tempfile::tempdir().unwrap();
    let system = FakeDisplay::new();
    system.system().ignores_changes = true;

    let mut game = start(folder.path(), system, saved(HD_ITEM));

    let text = fs::read_to_string(folder.path().join(FILE)).unwrap();
    assert!(text.contains("DP-1") && text.contains("1280"), "{text}");
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(HD)));

    game.system.system().use_mode(HD);
    game.wait(100);
    assert!(!folder.path().join(FILE).exists());
}

#[test]
fn a_normal_end_in_the_first_second_leaves_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let system = FakeDisplay::new();
    system.system().ignores_changes = true;
    let mut game = start(folder.path(), system, saved(HD_ITEM));

    game.window.close();

    assert!(!folder.path().join(FILE).exists());
}

#[test]
fn a_start_after_a_killed_start_is_borderless_until_the_player_keeps_a_mode() {
    let folder = tempfile::tempdir().unwrap();
    killed_start(folder.path());

    for _ in 0..2 {
        let mut game = start(folder.path(), FakeDisplay::new(), saved(HD_ITEM));
        assert_eq!(
            game.system.last_shown(),
            None,
            "the window opened borderless"
        );
        assert_eq!(game.window_mode(), WindowMode::Borderless);
        assert_eq!(game.display.kept(), &saved(HD_ITEM));
        game.window.close();
        assert!(folder.path().join(FILE).exists());
    }

    let mut game = start(folder.path(), FakeDisplay::new(), saved(HD_ITEM));
    game.apply(to_mode(HD_ITEM));
    game.wait(1000);
    assert!(folder.path().join(FILE).exists(), "nobody confirmed it");
    game.display.revert();
    game.wait(0);
    assert_eq!(game.window_mode(), WindowMode::Borderless);

    game.keep(to_mode(HD_ITEM));
    assert!(!folder.path().join(FILE).exists());
    // The old mode works again, so it is also the way back.
    game.apply(to_window_mode(WindowMode::Windowed));
    game.display.revert();
    game.wait(0);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(HD)));
}

/// The player can keep a window first, and then a mode in a later run.
#[test]
fn a_mode_that_the_player_keeps_in_a_later_run_removes_the_file() {
    let folder = tempfile::tempdir().unwrap();
    killed_start(folder.path());
    let values = with_window_mode(WindowMode::Windowed);
    let mut game = start(folder.path(), FakeDisplay::new(), values);

    game.keep(to_mode(HD_ITEM));

    assert!(!folder.path().join(FILE).exists());
}

#[test]
fn a_different_saved_mode_can_start() {
    let folder = tempfile::tempdir().unwrap();
    killed_start(folder.path());

    let game = start(folder.path(), FakeDisplay::new(), saved(QHD_ITEM));

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(QHD)));
}

#[test]
fn a_file_that_cannot_be_written_gives_a_borderless_start() {
    let folder = tempfile::tempdir().unwrap();
    let not_a_folder = folder.path().join("file");
    fs::write(&not_a_folder, "").unwrap();

    let game = start(&not_a_folder, FakeDisplay::new(), saved(HD_ITEM));

    assert_eq!(game.system.last_shown(), None);
    assert_eq!(game.window_mode(), WindowMode::Borderless);
    assert_eq!(game.display.kept(), &saved(HD_ITEM));
}

/// The mode of the desktop is not a saved mode.
#[test]
fn a_start_with_no_saved_mode_writes_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let system = FakeDisplay::new();
    system.system().ignores_changes = true;
    let values = with_window_mode(WindowMode::Fullscreen);

    let game = start(folder.path(), system, values);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(QHD)));
    assert!(!folder.path().join(FILE).exists());
}
