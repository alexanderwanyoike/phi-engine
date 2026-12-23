mod fake_display;
mod start_guard;
mod window_place;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

use phi_render::{
    Confirm, DisplayChange, DisplayControl, DisplayMode, DisplayPatch, DisplaySettings,
    DisplayValues, RevertReason, WindowMode, WindowSize,
};
use web_time::Instant;

use self::fake_display::{FakeDisplay, HD, QHD, UHD, VGA};
use super::shown_window::ShownWindow;
use super::start_guard::StartGuard;
use super::WindowModes;
use crate::video_mode::test_mode::Mode;
use crate::video_mode::VideoMode;

const REFUSED: DisplayChange = DisplayChange::Reverted {
    reason: RevertReason::Refused,
};

const fn item(width: u32, height: u32, refresh_rate: u32) -> DisplayMode {
    DisplayMode {
        width,
        height,
        refresh_rate,
    }
}

const QHD_ITEM: DisplayMode = item(2560, 1440, 144);
const HD_ITEM: DisplayMode = item(1280, 720, 60);
const VGA_ITEM: DisplayMode = item(640, 480, 60);
/// The mode covers both monitors.
const WIDE_ITEM: DisplayMode = item(5120, 1440, 60);

/// A game in a window of the fake system.
struct Game {
    system: FakeDisplay,
    display: DisplayControl,
    window: WindowModes<FakeDisplay>,
}

impl Game {
    fn start(window_mode: WindowMode) -> Self {
        Self::start_on(FakeDisplay::new(), window_mode)
    }

    fn start_on(system: FakeDisplay, window_mode: WindowMode) -> Self {
        Self::start_with(system, with_window_mode(window_mode), WindowMode::Windowed)
    }

    /// Starts with the values that the player saved. The window opened in the window mode
    /// `opened`.
    fn start_with(system: FakeDisplay, saved: DisplayValues, opened: WindowMode) -> Self {
        // A guard with no file lets each mode start.
        Self::start_guarded(system, saved, opened, StartGuard::default())
    }

    fn start_guarded(
        system: FakeDisplay,
        saved: DisplayValues,
        opened: WindowMode,
        guard: StartGuard,
    ) -> Self {
        let mut game = Self::open(system, saved, opened, guard);
        game.wait(0);
        game
    }

    /// A game that did not start its renderer. The window opened in the window mode `opened`.
    fn open(
        system: FakeDisplay,
        saved: DisplayValues,
        opened: WindowMode,
        guard: StartGuard,
    ) -> Self {
        let mut display = DisplayControl::new(saved);
        let window = WindowModes::new(system.clone(), opened, guard, &mut display);
        Self {
            system,
            display,
            window,
        }
    }

    /// Lets the time go on, as the host does between two frames.
    fn wait(&mut self, milliseconds: u64) {
        let time = Duration::from_millis(milliseconds);
        self.system.system().now += time;
        self.display.advance(time);
        let clock = || self.system.system().now;
        self.window.update(&mut self.display, clock);
        self.handle_new_scale();
    }

    /// winit keeps the logical size of a window that comes to a monitor with another scale, if
    /// the host gives no size.
    fn handle_new_scale(&mut self) {
        let Some(scale) = self.system.system().new_scale.take() else {
            return;
        };
        let size = self.window.size_at_new_scale(scale, self.now());
        let mut system = self.system.system();
        let side = |side: u32| (f64::from(side) * scale).round() as u32;
        let WindowSize { width, height } = system.window_size;
        system.window_size = size.unwrap_or(WindowSize {
            width: side(width),
            height: side(height),
        });
    }

    fn now(&self) -> Instant {
        self.system.system().now
    }

    fn apply(&mut self, patch: DisplayPatch) {
        self.display.apply(&patch, Confirm::default()).unwrap();
        self.wait(0);
    }

    fn keep(&mut self, patch: DisplayPatch) {
        self.apply(patch);
        self.display.confirm();
        self.wait(1000);
    }

    fn window_mode(&self) -> WindowMode {
        self.display.current().settings.window_mode
    }

    fn is_at(&self, mode: Mode) -> bool {
        self.system.size() == mode.size()
    }
}

fn with_window_mode(window_mode: WindowMode) -> DisplayValues {
    DisplayValues::from(DisplaySettings {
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

#[test]
fn the_player_gets_the_modes_of_the_monitor_that_have_room() {
    let game = Game::start(WindowMode::Windowed);

    // The monitors have 3840 x 1440 pixels together, so 3840 x 2160 has no room.
    assert_eq!(game.display.modes(), [QHD_ITEM, HD_ITEM]);
    let ids: Vec<_> = game.display.monitors().iter().map(|m| &m.id).collect();
    assert_eq!(ids, ["DP-1", "DP-2"]);
    assert_eq!(game.display.window_monitor(), Some("DP-1"));
}

#[test]
fn a_system_with_no_screen_limit_gives_all_modes() {
    let system = FakeDisplay::new();
    system.system().has_screen_limit = false;

    let game = Game::start_on(system, WindowMode::Windowed);

    let list = [item(3840, 2160, 60), WIDE_ITEM, QHD_ITEM, HD_ITEM];
    assert_eq!(game.display.modes(), list);
}

/// A small mode makes the area of the monitors smaller, and the X screen keeps its size.
#[test]
fn the_list_keeps_its_modes_during_exclusive_fullscreen() {
    let mut game = Game::start(WindowMode::Windowed);
    let list = game.display.modes().to_vec();

    for (mode, wanted) in [(QHD_ITEM, QHD), (HD_ITEM, HD), (QHD_ITEM, QHD)] {
        game.keep(to_mode(mode));

        assert_eq!(
            game.system.last_shown(),
            Some(ShownWindow::Exclusive(wanted))
        );
        assert!(game.is_at(wanted));
        assert_eq!(game.display.modes(), list, "in {mode}");
        assert_eq!(game.display.change(), DisplayChange::Kept);
    }
}

#[test]
fn the_list_follows_the_monitors_after_exclusive_fullscreen() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    game.keep(to_window_mode(WindowMode::Windowed));
    assert_eq!(game.display.modes(), [QHD_ITEM, HD_ITEM]);

    game.system.system().use_mode(HD);
    game.window.read_monitors(&mut game.display);

    assert_eq!(game.display.modes(), [HD_ITEM]);
}

#[test]
fn the_old_window_and_mode_come_back_after_the_time() {
    let mut game = Game::start(WindowMode::Windowed);
    game.apply(to_mode(HD_ITEM));
    assert!(game.is_at(HD));

    game.wait(15_000);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Windowed));
    assert!(game.is_at(QHD));
    assert_eq!(game.window_mode(), WindowMode::Windowed);
}

/// The kept value is the mode of the desktop, and not the mode of the monitor at that time.
#[test]
fn a_way_back_to_the_mode_of_the_desktop_leaves_the_small_mode() {
    let mut game = Game::start(WindowMode::Fullscreen);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(QHD)));
    game.apply(to_mode(HD_ITEM));
    game.wait(1000);
    assert!(game.is_at(HD));

    game.display.revert();
    game.wait(0);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(QHD)));
    assert_eq!(game.window_mode(), WindowMode::Fullscreen);
}

/// The monitor can still have the small mode when the next change comes.
#[test]
fn a_change_before_the_desktop_has_its_mode_again_does_not_lose_that_mode() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    game.system.system().ignores_changes = true;
    game.apply(to_window_mode(WindowMode::Windowed));
    assert!(game.is_at(HD), "the monitor is slow");
    game.system.system().ignores_changes = false;

    game.display.reset(DisplaySettings {
        window_mode: WindowMode::Fullscreen,
        ..DisplaySettings::default()
    });
    game.wait(0);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(QHD)));
}

#[test]
fn a_mode_that_is_gone_is_refused_with_no_change_of_the_window() {
    let mut game = Game::start(WindowMode::Windowed);
    game.system.system().modes.retain(|mode| *mode != HD);

    game.apply(to_mode(HD_ITEM));

    assert_eq!(game.display.change(), REFUSED);
    assert_eq!(game.window_mode(), WindowMode::Windowed);
    assert_eq!(game.system.last_shown(), None);
    assert_eq!(game.display.modes(), [QHD_ITEM]);
}

#[test]
fn a_mode_that_the_system_cannot_use_is_refused_with_no_change_of_the_window() {
    let mut game = Game::start(WindowMode::Windowed);
    game.system.system().unusable = Some(HD);

    game.apply(to_mode(HD_ITEM));

    assert_eq!(game.display.change(), REFUSED);
    assert_eq!(game.system.last_shown(), None);
}

#[test]
fn a_mode_that_the_driver_ignores_is_refused_after_a_second() {
    let mut game = Game::start(WindowMode::Windowed);
    game.system.system().ignores_changes = true;
    game.apply(to_mode(HD_ITEM));
    game.wait(999);
    assert!(matches!(
        game.display.change(),
        DisplayChange::Waiting { .. }
    ));

    game.wait(1);

    assert_eq!(game.display.change(), REFUSED);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Windowed));
}

/// The events with the new mode come only after the change.
#[test]
fn the_check_of_a_slow_change_starts_after_the_change() {
    let mut game = Game::start(WindowMode::Windowed);
    game.system.system().show_time = Duration::from_secs(2);
    game.system.system().ignores_changes = true;
    game.apply(to_mode(HD_ITEM));
    game.wait(0);

    game.system.system().use_mode(HD);
    game.wait(1);

    assert!(matches!(
        game.display.change(),
        DisplayChange::Waiting { .. }
    ));
    assert_eq!(game.window_mode(), WindowMode::Fullscreen);
}

/// The old mode can stop working too. Then the window must not try the two modes again and again.
#[test]
fn two_modes_that_the_driver_ignores_end_in_borderless() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    game.system.system().ignores_changes = true;
    game.system.system().use_mode(UHD);
    game.apply(to_mode(QHD_ITEM));

    game.wait(1000);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Exclusive(HD)));
    game.wait(1000);

    assert_eq!(game.window_mode(), WindowMode::Borderless);
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Borderless));
    assert_eq!(game.display.kept().fullscreen_mode, Some(HD_ITEM));
}

/// For example, X11 has no list with the current mode of a rotated monitor.
#[test]
fn a_monitor_that_is_not_in_a_mode_of_its_list_has_no_modes() {
    let system = FakeDisplay::new();
    system.system().modes = vec![HD];

    let game = Game::start_on(system, WindowMode::Fullscreen);

    assert!(!game.display.support().modes);
    assert!(game.display.modes().is_empty());
    assert_eq!(game.system.last_shown(), Some(ShownWindow::Borderless));
    assert_eq!(game.window_mode(), WindowMode::Fullscreen);
}

#[test]
fn a_system_with_no_exclusive_fullscreen_has_no_lists_and_is_borderless() {
    let system = FakeDisplay::new();
    system.system().has_fullscreen = false;

    let mut game = Game::start_on(system, WindowMode::Fullscreen);

    assert_eq!(game.system.last_shown(), Some(ShownWindow::Borderless));
    assert_eq!(game.window_mode(), WindowMode::Borderless);
    assert_eq!(
        game.display.kept().settings.window_mode,
        WindowMode::Fullscreen
    );
    assert!(game.display.monitors().is_empty() && !game.display.support().modes);

    game.apply(to_window_mode(WindowMode::Borderless));
    assert_eq!(
        game.display.kept().settings.window_mode,
        WindowMode::Borderless
    );
}

#[test]
fn a_window_on_another_monitor_gives_the_modes_of_that_monitor() {
    let mut game = Game::start(WindowMode::Windowed);
    game.system.system().window_monitor = 1;

    game.window.window_changed(&mut game.display);

    assert_eq!(game.display.window_monitor(), Some("DP-2"));
    assert_eq!(game.display.modes(), [HD_ITEM]);
}

/// winit keeps the mode of one monitor only, so the first one must get its mode back before.
#[test]
fn each_monitor_gets_its_mode_back_when_the_game_goes_to_another_one() {
    let mut game = Game::start(WindowMode::Windowed);
    game.system.system().modes.push(VGA);
    game.keep(to_mode(HD_ITEM));
    game.system.system().window_monitor = 1;
    game.window.window_changed(&mut game.display);

    game.keep(to_mode(VGA_ITEM));
    assert_eq!(game.system.sizes(), [QHD.size(), VGA.size()]);

    game.window.close();
    assert_eq!(game.system.sizes(), [QHD.size(), HD.size()]);
}

#[test]
fn a_patch_with_the_monitor_of_the_window_changes_nothing() {
    let mut game = Game::start(WindowMode::Windowed);
    game.apply(DisplayPatch {
        monitor: Some("DP-1".to_owned()),
        ..DisplayPatch::default()
    });

    assert_eq!(game.display.change(), DisplayChange::None);
}

#[test]
fn a_window_that_the_system_took_out_of_fullscreen_stays_a_window() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    game.system.system().shown.push(ShownWindow::Windowed);

    let now = game.now();
    game.window.follow_window(&mut game.display, now);
    game.wait(0);

    assert_eq!(game.window_mode(), WindowMode::Windowed);
    let shown = game.system.system().shown.len();
    drop(game.window);
    assert_eq!(game.system.system().shown.len(), shown, "nothing to leave");
}

#[test]
fn a_window_with_no_frames_needs_the_end_of_the_check_and_of_the_time() {
    let mut game = Game::start(WindowMode::Windowed);
    let next = |game: &Game| {
        let next = game.window.next_update(&game.display, game.now())?;
        Some(next.duration_since(game.now()).as_millis())
    };
    assert_eq!(next(&game), None);

    game.apply(to_mode(HD_ITEM));
    assert_eq!(next(&game), Some(1000));
    game.wait(1000);
    assert_eq!(next(&game), Some(14_000));
    game.display.confirm();
    assert_eq!(next(&game), None);
}

#[test]
fn the_desktop_gets_its_mode_back_at_the_end() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));

    game.window.close();
    assert!(game.is_at(QHD));

    let shown = game.system.system().shown.len();
    drop(game.window);
    assert_eq!(game.system.system().shown.len(), shown, "one time only");
}

#[test]
fn the_desktop_gets_its_mode_back_when_the_game_panics() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    let system = game.system.clone();

    let result = catch_unwind(AssertUnwindSafe(move || {
        let _game = game;
        panic!("the game has a bug");
    }));

    assert!(result.is_err());
    assert_eq!(system.last_shown(), Some(ShownWindow::Borderless));
    assert_eq!(system.size(), QHD.size());
}

/// A second panic during the first one would end the process with no message of the first one.
#[test]
fn a_panic_when_the_desktop_gets_its_mode_back_does_not_try_it_again() {
    let mut game = Game::start(WindowMode::Windowed);
    game.keep(to_mode(HD_ITEM));
    let system = game.system.clone();
    let shown = system.system().shown.len();
    system.system().panics_once = true;

    let result = catch_unwind(AssertUnwindSafe(move || {
        game.apply(to_window_mode(WindowMode::Windowed));
    }));

    assert!(result.is_err());
    assert_eq!(system.system().shown.len(), shown + 1);
}
