//! A saved video mode that ends the game at one start does not end it at the next one.

use std::fs;
use std::path::Path;

use phi_render::{DisplayMode, DisplayValues, WindowMode};
use phi_storage::{Storage, StorageTarget};
use phi_test_log::log_text;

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
    Game::start_guarded(system, values, WindowMode::Borderless, guard(folder))
}

fn guard(folder: &Path) -> StartGuard {
    let path = folder.to_owned();
    let store = Storage::open(StorageTarget::GameFolder { path }, "game");
    StartGuard::new(store.side_file(StartGuard::FILE))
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

/// The start of the renderer comes between the window and the first update, and it can be slow or
/// end the game.
#[test]
fn a_game_that_ends_before_the_first_change_of_the_mode_leaves_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let guard = guard(folder.path());

    let values = saved(HD_ITEM);
    let mut game = Game::open(FakeDisplay::new(), values, WindowMode::Borderless, guard);

    assert!(!folder.path().join(FILE).exists());
    game.system.system().ignores_changes = true;
    game.wait(0);
    assert!(folder.path().join(FILE).exists());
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

/// The scripts of the first frame run before the first update of the window.
#[test]
fn the_first_frame_after_a_killed_start_already_has_borderless() {
    let folder = tempfile::tempdir().unwrap();
    killed_start(folder.path());
    let guard = guard(folder.path());
    let values = saved(HD_ITEM);
    let mut game = Game::open(FakeDisplay::new(), values, WindowMode::Borderless, guard);
    assert_eq!(game.window_mode(), WindowMode::Borderless);
    assert_eq!(game.display.kept(), &saved(HD_ITEM));

    game.apply(to_window_mode(WindowMode::Windowed));
    game.wait(15_000);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Borderless));
}

/// A script of the first frame puts the game in a window, and the saved mode comes later.
#[test]
fn a_saved_mode_that_comes_after_the_first_update_has_a_file_too() {
    let folder = tempfile::tempdir().unwrap();
    let system = FakeDisplay::new();
    system.system().ignores_changes = true;
    let guard = guard(folder.path());
    let mut game = Game::open(system, saved(HD_ITEM), WindowMode::Borderless, guard);

    game.apply(to_window_mode(WindowMode::Windowed));
    assert!(!folder.path().join(FILE).exists());
    game.wait(15_000);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(HD)));
    assert!(folder.path().join(FILE).exists());
}

#[test]
fn no_saved_mode_starts_after_a_killed_start_and_the_file_does_not_change() {
    let folder = tempfile::tempdir().unwrap();
    killed_start(folder.path());
    let text = fs::read_to_string(folder.path().join(FILE)).unwrap();

    for (mode, monitor) in [(QHD_ITEM, 0), (HD_ITEM, 1)] {
        let system = FakeDisplay::new();
        system.system().window_monitor = monitor;
        let log = log_text(|| {
            let mut game = start(folder.path(), system, saved(mode));
            game.wait(1000);

            assert_eq!(game.system.last_shown(), None, "{mode} on {monitor}");
        });

        assert!(log.contains("An earlier start did not end"), "{log}");
        assert_eq!(fs::read_to_string(folder.path().join(FILE)).unwrap(), text);
    }
}

/// The saved mode can be absent for some time, for example because its monitor is not connected.
#[test]
fn fullscreen_at_the_mode_of_the_desktop_does_not_remove_the_file_of_a_killed_start() {
    let folder = tempfile::tempdir().unwrap();
    killed_start(folder.path());
    let system = FakeDisplay::new();
    system.system().modes.retain(|mode| *mode != HD);

    let mut game = start(folder.path(), system, saved(HD_ITEM));
    game.wait(1000);
    game.window.close();

    assert!(game
        .system
        .system()
        .shown
        .contains(&ShownWindow::Exclusive(QHD)));
    assert!(folder.path().join(FILE).exists());
}

#[test]
fn a_file_that_cannot_be_written_gives_a_borderless_start() {
    let folder = tempfile::tempdir().unwrap();
    let not_a_folder = folder.path().join("file");
    fs::write(&not_a_folder, "").unwrap();

    let log = log_text(|| {
        let game = start(&not_a_folder, FakeDisplay::new(), saved(HD_ITEM));

        assert_eq!(game.system.last_shown(), None);
        assert_eq!(game.window_mode(), WindowMode::Borderless);
        assert_eq!(game.display.kept(), &saved(HD_ITEM));
    });

    assert!(log.contains("Cannot write the file"), "{log}");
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

#[test]
fn a_refused_mode_that_does_not_end_the_game_leaves_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let ignores = FakeDisplay::new();
    ignores.system().ignores_changes = true;
    let refuses = FakeDisplay::new();
    refuses.system().unusable = Some(HD);

    for system in [ignores, refuses] {
        let mut game = start(folder.path(), system, saved(HD_ITEM));
        // The check of the mode, and then the check of the way back.
        game.wait(1000);
        game.wait(1000);

        assert_eq!(game.window_mode(), WindowMode::Borderless);
        assert!(!folder.path().join(FILE).exists());
    }
}

/// A virus scanner can lock the file. A folder with the same name also cannot be deleted as a
/// file.
#[test]
fn the_end_of_the_game_deletes_a_file_that_the_system_did_not_let_go_before() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(FILE);
    let system = FakeDisplay::new();
    system.system().ignores_changes = true;
    let mut game = start(folder.path(), system, saved(HD_ITEM));
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    game.system.system().use_mode(HD);
    let log = log_text(|| {
        game.wait(100);
        game.wait(100);
    });
    assert_eq!(log.matches("Cannot remove the file").count(), 1, "{log}");
    fs::remove_dir(&file).unwrap();
    fs::write(&file, "").unwrap();

    game.window.close();

    assert!(!file.exists());
}
