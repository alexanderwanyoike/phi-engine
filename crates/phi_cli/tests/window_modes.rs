//! A desktop window goes to exclusive fullscreen at a listed video mode, and the desktop gets its
//! own mode back. Each test starts a virtual X11 screen of its own and changes only that screen.
//! The tests need Xvfb, xrandr, metacity, wmctrl, xmessage, xdotool and an OpenGL driver, so
//! `cargo test` runs them only on request. CI and a Linux computer run them with
//! `cargo test --workspace --test window_modes -- --ignored --test-threads=1`.
#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use phi_rpc::{RpcClient, RpcSession};
use serde_json::{json, Value};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
#[path = "window_modes/requests_before_renderer.rs"]
mod requests_before_renderer;
#[path = "support/running.rs"]
mod running;
#[path = "support/virtual_screen.rs"]
mod virtual_screen;
use fixture_copy::fresh_copy;
use fixture_files::remove_old;
use running::{Running, TIME_LIMIT};
use virtual_screen::VirtualScreen;

const GAME: &str = "display_at_exit";
/// The file that the game writes before it goes to a saved mode at its start.
const GUARD: &str = "fullscreen-start.toml";
const DESKTOP: &str = "2560x1440";
const SMALL: &str = "1280x720";
/// The output of the numbers that `cvt` gives for each size at 60 Hz.
const MODES: [(&str, &str); 3] = [
    (DESKTOP, "241.5 2560 2608 2640 2720 1440 1443 1448 1481"),
    ("1920x1080", "148.5 1920 2008 2052 2200 1080 1084 1089 1125"),
    (SMALL, "74.25 1280 1390 1430 1650 720 725 730 750"),
];

/// Two modes of a real laptop panel of 144 Hz. winit gives them 288 Hz and 72 Hz, because it does
/// not read their flags.
const DOUBLE_SCAN: (&str, &str) = (
    "1440x810",
    "364.724 1440 1464 1480 1520 810 811 814 833 DoubleScan",
);
const INTERLACE: (&str, &str) = (
    "1024x768",
    "74.367 1024 1032 1208 1264 768 768 776 817 Interlace",
);

/// A game window on a virtual screen that has a list of video modes.
struct Window {
    project: PathBuf,
    game: Running,
    screen: VirtualScreen,
}

impl Window {
    fn open(test: &str) -> Self {
        Self::open_with(test, &[])
    }

    fn open_with(test: &str, variables: &[(&str, &Path)]) -> Self {
        let project = fresh_copy(GAME, test);
        let screen = VirtualScreen::start(test, &format!("{DESKTOP}x24"));
        for mode in MODES {
            add_mode(&screen, mode);
        }
        let desktop = mode_name(DESKTOP);
        xrandr(&screen, &["--output", "screen", "--mode", &desktop]);

        let game = screen.start_game(&project, &["--rpc", "--render-level", "basic"], variables);
        let window = Self {
            project,
            game,
            screen,
        };
        wait_until("the game starts", || window.display().is_some());
        assert_eq!(window.screen_mode(), DESKTOP);
        window
    }

    /// Ends the game with its saved settings, and starts it again on the same screen.
    fn start_again(&mut self) {
        // This change of the text scale makes the game quit.
        self.change(&["settings-set", "--text-scale", "1.5"]);
        self.wait_for_end_in(DESKTOP);
        let options = ["--rpc", "--render-level", "basic"];
        self.game = self.screen.start_game(&self.project, &options, &[]);
        wait_until("the game starts again", || self.display().is_some());
    }

    /// Saves the settings and waits for the file.
    fn save(&self) {
        self.change(&["settings-save"]);
        wait_until("the settings file", || {
            self.settings_folder().join("settings.toml").exists()
        });
    }

    fn settings_folder(&self) -> PathBuf {
        let games = self.screen.user_folder.join("config/phi/games");
        games.join(GAME)
    }

    /// The real size of the window, as `900x500`.
    fn size(&self) -> String {
        let search = ["search", "--name", GAME, "getwindowgeometry"];
        let answer = self.screen.command("xdotool").args(search).output();
        let answer = answer.expect("xdotool runs").stdout;
        let text = String::from_utf8(answer).expect("the text of xdotool");
        let size = text.split("Geometry: ").last().unwrap_or_default();
        size.trim().to_owned()
    }

    fn width(&self) -> u32 {
        let size = self.size();
        let width = size.split('x').next();
        width.and_then(|width| width.parse().ok()).unwrap_or(0)
    }

    /// Changes the size of the window as a player does, until the settings follow it. A change
    /// in the first second is a change of the system, so it does not count.
    fn drag_to(&self, width: u32, height: u32) {
        let size = json!({ "width": width, "height": height });
        wait_until("the settings follow the window", || {
            for width in [width + 10, width] {
                let size = [width.to_string(), height.to_string()];
                let drag = ["search", "--name", GAME, "windowsize", &size[0], &size[1]];
                assert!(self.run("xdotool", &drag));
                self.wait_for_window_update();
            }
            self.current()["window_size"] == size
        });
    }

    fn current(&self) -> Value {
        self.display().expect("the state of the display")["current"].clone()
    }

    fn display(&self) -> Option<Value> {
        let answer = self.screen.rpc(&self.project, &["display"]);
        serde_json::from_slice(&answer.stdout).ok()
    }

    /// The number of the last frame of the game. This question draws no frame.
    fn frame(&self) -> Value {
        let answer = self.screen.rpc(&self.project, &["state"]);
        let state: Value = serde_json::from_slice(&answer.stdout).expect("the state of the game");
        state["frame"].clone()
    }

    fn modes(&self) -> Value {
        self.display().expect("the state of the display")["modes"].clone()
    }

    fn change(&self, request: &[&str]) {
        let answer = self.screen.rpc(&self.project, request);
        let error = String::from_utf8_lossy(&answer.stderr);
        assert!(answer.status.success(), "{request:?} failed: {error}");
    }

    /// Waits until the game handled each event that the screen sent before this call. A key that
    /// is down when the game handles the focus is not a new press.
    fn wait_for_sent_events(&self) {
        // On X11, winit gives the game these events before the request.
        self.display().expect("the state of the display");
    }

    /// Waits until the game read the window after the events that the screen sent before this
    /// call. The host reads the window at the end of each turn of its event loop, so an answer in
    /// the turn of the events comes before that read. The events can also come in the next turn,
    /// so the wait is for a frame number two frames higher, which comes after that turn.
    fn wait_for_window_update(&self) {
        let frame = self.frame().as_u64().expect("a frame number");
        wait_until("two frames after the events", || {
            self.frame().as_u64().is_some_and(|now| now >= frame + 2)
        });
    }

    /// Runs a program on the virtual screen and tells if it succeeded.
    fn run(&self, program: &str, arguments: &[&str]) -> bool {
        let status = self.screen.command(program).args(arguments).status();
        status.expect("the program runs").success()
    }

    /// Goes to the mode with no wait for a confirm.
    fn go_to(&self, size: &str) {
        self.change(&["display-mode", &format!("{size}@60"), "--keep"]);
        self.wait_for_screen_mode(size);
    }

    /// The size of the video mode that the virtual screen really has.
    fn screen_mode(&self) -> String {
        let state = xrandr(&self.screen, &["--current"]);
        let line = state.lines().find(|line| line.contains('*'));
        let name = line.and_then(|line| line.split_whitespace().next());
        let name = name.expect("the screen has a video mode");
        name.trim_start_matches("phi-").to_owned()
    }

    fn wait_for_screen_mode(&self, size: &str) {
        wait_until(size, || self.screen_mode() == size);
    }

    /// Checks also that the game did not go back before its end.
    fn wait_for_end_in(&mut self, size: &str) {
        assert!(self.game.wait_for_end().success());
        assert_eq!(self.screen_mode(), size);
    }
}

fn mode_name(size: &str) -> String {
    format!("phi-{size}")
}

fn add_mode(screen: &VirtualScreen, (size, timing): (&str, &str)) {
    let name = mode_name(size);
    let mut new_mode = vec!["--newmode", &name];
    new_mode.extend(timing.split(' '));
    xrandr(screen, &new_mode);
    xrandr(screen, &["--addmode", "screen", &name]);
}

/// The number of a mode, as `0x3b1`. xrandr finds a mode with DoubleScan only by its number.
fn mode_number(screen: &VirtualScreen, size: &str) -> String {
    let modes = xrandr(screen, &["--current", "--verbose"]);
    let name = mode_name(size);
    let line = modes.lines().find(|line| line.contains(&name));
    let number = line.and_then(|line| line.split_whitespace().nth(1));
    let number = number.expect("the screen has the mode");
    number.trim_matches(['(', ')']).to_owned()
}

fn xrandr(screen: &VirtualScreen, arguments: &[&str]) -> String {
    let output = screen.command("xrandr").args(arguments).output();
    let output = output.expect("xrandr runs");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "xrandr {arguments:?}: {error}");
    String::from_utf8(output.stdout).expect("the text of xrandr")
}

/// The file of the C library that this test uses.
fn c_library() -> PathBuf {
    let maps = fs::read_to_string("/proc/self/maps").expect("the files in the memory");
    let mut files = maps
        .lines()
        .filter_map(|line| line.split_whitespace().last());
    let library = files.find(|file| file.contains("/libc.so"));
    PathBuf::from(library.expect("the C library"))
}

fn wait_until(what: &str, is_true: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_true() {
        assert!(start.elapsed() < TIME_LIMIT, "no end of the wait: {what}");
        sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_player_goes_to_a_small_mode_and_back_and_keeps_all_modes() {
    let window = Window::open("modes_small_and_back");
    let all = json!([
        { "width": 2560, "height": 1440, "refresh_rate": 60 },
        // The mode that Xvfb starts with has no refresh rate, and Xvfb always keeps it.
        { "width": 2560, "height": 1440, "refresh_rate": 0 },
        { "width": 1920, "height": 1080, "refresh_rate": 60 },
        { "width": 1280, "height": 720, "refresh_rate": 60 },
    ]);
    assert_eq!(window.modes(), all);

    for size in [DESKTOP, SMALL, DESKTOP] {
        window.go_to(size);
        assert_eq!(window.modes(), all, "after {size}");
    }
}

#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_mode_with_double_scan_or_interlace_is_not_in_the_list() {
    let window = Window::open("modes_with_flags");
    let mut expected = window.modes();
    add_mode(&window.screen, DOUBLE_SCAN);
    add_mode(&window.screen, INTERLACE);
    // The last new mode shows that the game read the list after all the changes.
    let last = ("800x600", "40 800 840 968 1056 600 601 605 628");
    add_mode(&window.screen, last);

    // The host reads the modes before each change of the window.
    window.go_to(SMALL);

    let list = expected.as_array_mut().expect("the list of modes");
    list.push(json!({ "width": 800, "height": 600, "refresh_rate": 60 }));
    assert_eq!(window.modes(), expected);
}

#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_desktop_that_uses_a_double_scan_mode_gets_borderless_fullscreen_and_no_list() {
    let window = Window::open("modes_double_scan_desktop");
    add_mode(&window.screen, DOUBLE_SCAN);
    let (size, _) = DOUBLE_SCAN;
    let mode = mode_number(&window.screen, size);
    let same_screen = ["--fb", DESKTOP, "--output", "screen", "--mode", &mode];
    xrandr(&window.screen, &same_screen);

    window.change(&["window-mode", "fullscreen", "--keep"]);

    let state = window.display().expect("the state of the display");
    assert_eq!(state["modes"], json!([]), "{state}");
    assert_eq!(state["supports"]["modes"], false);
    let output = window.screen.game_output();
    assert!(
        output.contains("the window uses borderless fullscreen"),
        "{output}"
    );
    assert_eq!(window.screen_mode(), size);
}

/// The guard for `x11_monitor_events.rs` of `phi_engine`.
#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_mode_change_from_outside_is_in_the_list_of_monitors() {
    let window = Window::open("modes_outside");
    let mode = mode_name("1920x1080");
    let same_screen = ["--fb", DESKTOP, "--output", "screen", "--mode", &mode];
    xrandr(&window.screen, &same_screen);

    // The host reads the monitors before each change of the window.
    window.change(&["window-mode", "borderless", "--keep"]);

    let state = window.display().expect("the state of the display");
    let monitor = &state["monitors"][0];
    assert_eq!(
        (&monitor["width"], &monitor["height"]),
        (&json!(1920), &json!(1080))
    );
}

/// The frame limit of the game is 20, so each frame waits for up to 50 milliseconds. With an open
/// connection, the change and the request come in the same wait in most rounds.
#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_request_sees_the_changes_that_came_before_it() {
    let window = Window::open("modes_before_request");
    let session = RpcSession::load(&window.project).expect("the session of the game");
    let mut client = RpcClient::connect(&session).expect("a connection to the game");
    let modes = [("1920x1080", 1920), (SMALL, 1280)];

    for (round, (size, width)) in (1..=10).zip(modes.into_iter().cycle()) {
        // Each round starts at a different time of the frame.
        sleep(Duration::from_millis(5 * round));
        let mode = mode_name(size);
        let same_screen = ["--fb", DESKTOP, "--output", "screen", "--mode", &mode];
        xrandr(&window.screen, &same_screen);
        let size = json!({ "width": 64 + round, "height": 64 });
        let change = json!({ "size": size, "keep": true });
        client
            .call("render.set_display", change)
            .expect("a change of the window");

        let state = window.display().expect("the state of the display");
        assert_eq!(state["monitors"][0]["width"], width, "round {round}");
    }
}

#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_game_that_cannot_use_libxrandr_offers_no_exclusive_fullscreen() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("modes_no_libxrandr_folder");
    remove_old(&folder);
    fs::create_dir_all(&folder).expect("the library folder");
    // `x11-dl` looks for a missing library in a second place, so the C library, which has no
    // RandR functions, takes its name.
    symlink(c_library(), folder.join("libXrandr.so.2")).expect("the library with no functions");

    let variables = [("LD_LIBRARY_PATH", folder.as_path())];
    let window = Window::open_with("modes_no_libxrandr", &variables);

    let state = window.display().expect("the state of the display");
    let supports = &state["supports"];
    assert_eq!(supports["modes"], false);
    assert_eq!(supports["window_modes"], json!(["windowed", "borderless"]));
    let output = window.screen.game_output();
    assert_eq!(output.matches("libXrandr").count(), 1, "{output}");
}

#[test]
#[ignore = "needs Xvfb, xrandr and xmessage"]
fn the_old_mode_comes_back_after_the_time_while_the_window_is_hidden() {
    let window = Window::open("modes_hidden");
    window.change(&["display-mode", "1280x720@60"]);
    window.wait_for_screen_mode(SMALL);
    let start = Instant::now();

    let mut cover = window.screen.command("xmessage");
    cover.args(["-geometry", "2560x1440+0+0", "A window that hides the game"]);
    let _cover = Running(cover.spawn().expect("xmessage starts"));
    wait_until("the game draws no frames", || {
        let frame = window.frame();
        sleep(Duration::from_millis(500));
        window.frame() == frame
    });
    let last_frame = window.frame();

    window.wait_for_screen_mode(DESKTOP);
    assert_eq!(window.frame(), last_frame, "the window was not hidden");
    assert!(start.elapsed() > Duration::from_secs(10), "no wait");
    let state = window.display().expect("the state of the display");
    assert_eq!(state["reason"], "timeout", "{state}");
}

#[test]
#[ignore = "needs Xvfb, xrandr, metacity and wmctrl"]
fn the_close_button_gives_the_desktop_its_mode_back() {
    let mut window = Window::open("modes_close_button");
    let _window_manager = window.screen.start_window_manager();
    window.go_to(SMALL);

    window.screen.close(GAME, &mut window.game);

    window.wait_for_end_in(DESKTOP);
}

#[test]
#[ignore = "needs Xvfb, xrandr, metacity, wmctrl and xdotool"]
fn one_long_key_press_applies_a_mode_but_does_not_keep_it() {
    let window = Window::open("modes_long_press");
    // The window manager takes the focus from the window for a moment when the mode changes.
    let _window_manager = window.screen.start_window_manager();
    wait_until("the window manager knows the window", || {
        window.run("wmctrl", &["-a", GAME])
    });
    let focus = ["search", "--name", GAME, "windowfocus", "--sync"];
    assert!(window.run("xdotool", &focus));
    window.wait_for_sent_events();
    assert!(window.run("xdotool", &["key", "Down"]));

    assert!(window.run("xdotool", &["keydown", "Return"]));
    window.wait_for_screen_mode(SMALL);
    // The key repeats after about half a second.
    sleep(Duration::from_secs(1));
    assert!(window.run("xdotool", &["keyup", "Return"]));

    let state = window.display().expect("the state of the display");
    assert_eq!(state["change"], "waiting", "{state}");

    assert!(window.run("xdotool", &["key", "Return"]));
    wait_until("the new press keeps the mode", || {
        window
            .display()
            .is_some_and(|state| state["change"] == "kept")
    });
}

#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_quit_in_a_frame_gives_the_desktop_its_mode_back() {
    let mut window = Window::open("modes_quit_frame");
    window.go_to(SMALL);

    window.change(&["settings-set", "--text-scale", "1.5"]);

    window.wait_for_end_in(DESKTOP);
}

#[test]
#[ignore = "needs Xvfb and xrandr"]
fn a_quit_in_an_rpc_step_gives_the_desktop_its_mode_back() {
    let mut window = Window::open("modes_quit_step");
    window.go_to(SMALL);

    // The game can end before the answer arrives.
    window.screen.rpc(&window.project, &["step", "2000"]);

    window.wait_for_end_in(DESKTOP);
}

#[test]
#[ignore = "needs Xvfb, xrandr and xdotool"]
fn the_next_start_has_the_mode_and_the_window_size_of_the_player() {
    let mut window = Window::open("modes_next_start");
    window.change(&["window-size", "900x500", "--keep"]);
    wait_until("the new size", || window.size() == "900x500");
    window.go_to(SMALL);
    window.save();
    let guard = window.settings_folder().join(GUARD);

    window.start_again();

    window.wait_for_screen_mode(SMALL);
    wait_until("the mode is correct", || !guard.exists());
    window.change(&["window-mode", "windowed", "--keep"]);
    window.wait_for_screen_mode(DESKTOP);
    wait_until("the old size", || window.size() == "900x500");
}

#[test]
#[ignore = "needs Xvfb, xrandr and xdotool"]
fn the_next_start_has_the_window_size_that_the_player_dragged() {
    let mut window = Window::open("modes_dragged_size");
    window.drag_to(700, 400);
    window.save();

    window.start_again();

    let size = json!({ "width": 700, "height": 400 });
    assert_eq!(window.current()["window_size"], size);
    wait_until("the saved size", || window.size() == "700x400");
}

/// The file is what a game leaves when the system ends it during the change of the mode.
#[test]
#[ignore = "needs Xvfb, xrandr and xdotool"]
fn a_start_after_a_killed_start_is_borderless_until_the_player_keeps_a_mode() {
    let mut window = Window::open("modes_killed_start");
    window.go_to(SMALL);
    window.save();
    let guard = window.settings_folder().join(GUARD);
    let text = "monitor = \"screen\"\nmode = { width = 1280, height = 720, refresh_rate = 60 }\n";
    fs::write(&guard, text).expect("the file of the killed start");

    window.start_again();

    // The game reads the file one time, and it goes to no mode after that.
    wait_until("the game sees the file", || {
        window.current()["window_mode"] == "borderless"
    });
    assert_eq!(window.screen_mode(), DESKTOP);
    assert!(guard.exists());
    let output = window.screen.game_output();
    assert!(output.contains("An earlier start did not end"), "{output}");

    window.go_to(SMALL);
    wait_until("the player kept a mode", || !guard.exists());
}

#[test]
#[ignore = "needs Xvfb, xrandr, metacity, wmctrl and xdotool"]
fn a_maximized_window_and_a_fullscreen_of_the_window_manager_give_no_window_size() {
    let window = Window::open("modes_maximized");
    let _window_manager = window.screen.start_window_manager();
    window.drag_to(700, 400);
    let size = json!({ "width": 700, "height": 400 });

    for state in ["maximized_vert,maximized_horz", "fullscreen"] {
        let add = format!("add,{state}");
        assert!(window.run("wmctrl", &["-r", GAME, "-b", &add]));
        wait_until("a large window", || window.width() > 2500);
        window.wait_for_window_update();
        assert_eq!(window.current()["window_size"], size, "{state}");

        let remove = format!("remove,{state}");
        assert!(window.run("wmctrl", &["-r", GAME, "-b", &remove]));
        wait_until("the old size", || window.size() == "700x400");
        window.wait_for_window_update();
        assert_eq!(window.current()["window_size"], size, "{state}");
    }
}
