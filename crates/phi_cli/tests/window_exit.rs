//! A game that saves in its last frame keeps the save on each way out of the window host. winit
//! needs a display, so each test starts a virtual X11 screen of its own. The tests need Xvfb,
//! metacity and wmctrl, so `cargo test` runs them only on request. CI and a Linux computer run
//! them with `cargo test --workspace --test window_exit -- --ignored --test-threads=1`.
#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
use fixture_copy::fresh_copy;
use fixture_files::remove_old;

const GAME: &str = "saves_at_exit";
const SLOTS: [&str; 12] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
const TIME_LIMIT: Duration = Duration::from_secs(60);

/// A program that ends with the test.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // The program can end before the test does.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A game window on a virtual screen, with a user folder of its own.
struct Window {
    display: String,
    user_folder: PathBuf,
    project: PathBuf,
    game: Running,
    _screen: Running,
}

impl Window {
    /// Starts a copy of the fixture game that quits at the frame, or that never quits with 0.
    fn open(test: &str, quit_frame: u32, options: &[&str]) -> Self {
        Self::open_on("640x480x24", test, quit_frame, options)
    }

    fn open_on(screen: &str, test: &str, quit_frame: u32, options: &[&str]) -> Self {
        let user_folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        remove_old(&user_folder);
        fs::create_dir_all(&user_folder).expect("the user folder");
        let project = fresh_copy(GAME, test);
        let scene_file = project.join("scenes/main.scn");
        let text = fs::read_to_string(&scene_file).expect("the scene");
        let mut scene: Value = serde_json::from_str(&text).expect("the JSON of the scene");
        scene["entities"][0]["scripts"][0]["props"] = json!({ "quitFrame": quit_frame });
        fs::write(&scene_file, scene.to_string()).expect("the changed scene");

        let (screen, display) = start_screen(screen);
        let output = fs::File::create(user_folder.join("game.log")).expect("the output file");
        let mut game = Command::new(env!("CARGO_BIN_EXE_phi"));
        game.arg("run").arg(&project).args(options);
        game.stdout(output.try_clone().expect("the output file"));
        game.stderr(output);
        let game = start(&mut game, &display, &user_folder);
        Self {
            display,
            user_folder,
            project,
            game,
            _screen: screen,
        }
    }

    fn start_window_manager(&self) -> Running {
        let mut window_manager = self.command("metacity");
        window_manager.arg("--no-composite").stderr(Stdio::null());
        Running(window_manager.spawn().expect("the window manager starts"))
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        set_user(&mut command, &self.display, &self.user_folder);
        command
    }

    /// The game can close before the answer arrives, so the result says nothing.
    fn rpc(&self, request: &[&str]) {
        let mut rpc = self.command(env!("CARGO_BIN_EXE_phi"));
        rpc.args(["rpc", "--project"])
            .arg(&self.project)
            .args(request);
        rpc.output().expect("phi rpc runs");
    }

    /// The frame in the file of each slot, or nothing for a slot with no file.
    fn saved_frames(&self) -> Vec<Option<u64>> {
        let games = self.user_folder.join("data/phi/games");
        let saves = games.join(GAME).join("saves/progress");
        SLOTS
            .iter()
            .map(|slot| {
                let text = fs::read_to_string(saves.join(format!("{slot}.json"))).ok()?;
                let save: Value = serde_json::from_str(&text).expect("a complete save file");
                save["data"]["frame"].as_u64()
            })
            .collect()
    }

    fn wait_for_saves(&mut self) {
        let start = Instant::now();
        loop {
            // A game can save and then end between the two checks.
            let ended = self.has_ended();
            if !self.saved_frames().contains(&None) {
                return;
            }
            assert!(!ended, "the game ended before it saved");
            assert!(start.elapsed() < TIME_LIMIT, "the game saved nothing");
            sleep(Duration::from_millis(50));
        }
    }

    fn has_ended(&mut self) -> bool {
        let state = self.game.0.try_wait().expect("the state of the game");
        state.is_some()
    }

    fn wait_for_end(&mut self) -> ExitStatus {
        let start = Instant::now();
        loop {
            if let Some(status) = self.game.0.try_wait().expect("the state of the game") {
                return status;
            }
            assert!(start.elapsed() < TIME_LIMIT, "the game did not close");
            sleep(Duration::from_millis(20));
        }
    }

    /// The last frame, which must be in each slot.
    fn last_frame(&self) -> u64 {
        let frames = self.saved_frames();
        let last = frames[0].expect("the first slot has a save");
        assert_eq!(frames, [Some(last); SLOTS.len()], "a slot has an old save");
        last
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        if thread::panicking() {
            let output = fs::read_to_string(self.user_folder.join("game.log")).unwrap_or_default();
            eprintln!("The output of the game:\n{output}");
        }
    }
}

fn start_screen(size_and_depth: &str) -> (Running, String) {
    let mut screen = Command::new("Xvfb");
    screen
        .args(["-displayfd", "1", "-screen", "0", size_and_depth])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut screen = Running(screen.spawn().expect("Xvfb starts"));
    let output = screen.0.stdout.take().expect("the output of Xvfb");
    let mut number = String::new();
    BufReader::new(output)
        .read_line(&mut number)
        .expect("the number of the screen");
    (screen, format!(":{}", number.trim()))
}

fn start(command: &mut Command, display: &str, user_folder: &Path) -> Running {
    set_user(command, display, user_folder);
    Running(command.spawn().expect("the program starts"))
}

/// Keeps the program away from the screen and the files of the user of this computer.
fn set_user(command: &mut Command, display: &str, user_folder: &Path) {
    command
        .env("DISPLAY", display)
        .env_remove("WAYLAND_DISPLAY")
        .env("HOME", user_folder)
        .env("XDG_CONFIG_HOME", user_folder.join("config"))
        .env("XDG_DATA_HOME", user_folder.join("data"))
        // The software driver of OpenGL draws, also on a computer with a GPU.
        .env("WGPU_BACKEND", "gl")
        // The programs find no sound server and no session bus. A session bus would start services
        // that run on after the test.
        .env("XDG_RUNTIME_DIR", user_folder)
        .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
        .env("NO_AT_BRIDGE", "1")
        .env("GIO_USE_VFS", "local")
        .env("GSETTINGS_BACKEND", "memory");
}

#[test]
#[ignore = "needs Xvfb, metacity and wmctrl"]
fn the_close_button_keeps_the_last_save() {
    let mut window = Window::open("exit_close_button", 0, &["--render-level", "basic"]);
    let _window_manager = window.start_window_manager();
    window.wait_for_saves();

    // The first request can come before the window manager knows the window.
    let start = Instant::now();
    while !window.has_ended() {
        assert!(start.elapsed() < TIME_LIMIT, "the game did not close");
        let close = window.command("wmctrl").args(["-c", GAME]).status();
        close.expect("wmctrl runs");
        sleep(Duration::from_millis(500));
    }

    assert!(window.wait_for_end().success());
    window.last_frame();
}

#[test]
#[ignore = "needs Xvfb"]
fn a_quit_in_a_frame_keeps_the_save_of_that_frame() {
    let mut window = Window::open("exit_quit_frame", 5, &["--render-level", "basic"]);

    assert!(window.wait_for_end().success());
    assert_eq!(window.last_frame(), 5);
}

#[test]
#[ignore = "needs Xvfb"]
fn a_window_with_a_saves_folder_saves_only_there() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("exit_saves_folder_of_the_agent");
    remove_old(&folder);
    let path = folder.to_str().expect("a path in Unicode");
    let options = ["--render-level", "basic", "--saves", path];
    let mut window = Window::open("exit_saves_folder", 5, &options);

    assert!(window.wait_for_end().success());
    for slot in SLOTS {
        let file = folder.join(format!("saves/progress/{slot}.json"));
        assert!(file.is_file(), "no save at {}", file.display());
    }
    assert_eq!(window.saved_frames(), [None; SLOTS.len()]);
}

#[test]
#[ignore = "needs Xvfb"]
fn a_quit_in_an_rpc_step_keeps_the_last_save() {
    let quit_frame = 40;
    let options = ["--rpc", "--render-level", "basic"];
    let mut window = Window::open("exit_quit_rpc", quit_frame, &options);
    window.wait_for_saves();
    let before = window.saved_frames()[0].expect("a save");
    assert!(before < u64::from(quit_frame), "the step came too late");

    window.rpc(&["step", "40"]);

    assert!(window.wait_for_end().success());
    assert!(window.last_frame() >= u64::from(quit_frame));
}

#[test]
#[ignore = "needs Xvfb and an OpenGL driver"]
fn a_graphics_failure_keeps_the_last_save() {
    // The software renderer cannot draw to a screen with 16 bits for each pixel.
    let mut window = Window::open_on("640x480x16", "exit_graphics", 0, &["--rpc"]);
    window.wait_for_saves();
    let before = window.saved_frames()[0].expect("a save");

    // On this screen the game takes no frames of its own. The saves of the 50 frames of the step
    // keep the writes busy, so the last save of each slot waits. Only a frame or
    // `finish_last_saves` starts a save that waits, and no frame comes before the failure.
    window.rpc(&["step", "50"]);
    window.rpc(&["render-level", "basic"]);

    let end = window.wait_for_end();
    assert!(!end.success(), "the game reports the failure");
    assert!(window.last_frame() >= before + 50);
}
