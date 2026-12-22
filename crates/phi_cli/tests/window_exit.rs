//! A game that saves in its last frame keeps the save on each way out of the window host. winit
//! needs a display, so each test starts a virtual X11 screen of its own. The tests also need a
//! window manager, so CI does not run them. Run them on Linux with
//! `cargo test -p phi_cli --test window_exit -- --ignored --test-threads=1`.
#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
use fixture_copy::fresh_copy;
use fixture_files::remove_old;

const GAME: &str = "saves_at_exit";
const SLOTS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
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
    _window_manager: Running,
    _screen: Running,
}

impl Window {
    /// Starts a copy of the fixture game that quits at the frame, or that never quits with 0.
    fn open(test: &str, quit_frame: u32, options: &[&str]) -> Self {
        let user_folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        remove_old(&user_folder);
        fs::create_dir_all(&user_folder).expect("the user folder");
        let project = fresh_copy(GAME, test);
        let scene_file = project.join("scenes/main.scn");
        let text = fs::read_to_string(&scene_file).expect("the scene");
        let mut scene: Value = serde_json::from_str(&text).expect("the JSON of the scene");
        scene["entities"][0]["scripts"][0]["props"] = json!({ "quitFrame": quit_frame });
        fs::write(&scene_file, scene.to_string()).expect("the changed scene");

        let (screen, display) = start_screen();
        let mut window_manager = Command::new("dbus-run-session");
        window_manager
            .args(["--", "metacity", "--no-composite"])
            .stderr(Stdio::null());
        let window_manager = start(&mut window_manager, &display, &user_folder);
        let mut game = Command::new(env!("CARGO_BIN_EXE_phi"));
        game.arg("run").arg(&project).args(options);
        let game = start(&mut game, &display, &user_folder);
        Self {
            display,
            user_folder,
            project,
            game,
            _window_manager: window_manager,
            _screen: screen,
        }
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        set_user(&mut command, &self.display, &self.user_folder);
        command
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

    fn wait_for_saves(&self) {
        let start = Instant::now();
        while self.saved_frames().contains(&None) {
            assert!(start.elapsed() < TIME_LIMIT, "the game saved nothing");
            sleep(Duration::from_millis(50));
        }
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

fn start_screen() -> (Running, String) {
    let mut screen = Command::new("Xvfb");
    screen
        .args(["-displayfd", "1", "-screen", "0", "640x480x24"])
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
        // With no sound server and no session services of the user.
        .env("XDG_RUNTIME_DIR", user_folder);
}

#[test]
#[ignore = "needs Xvfb, metacity and wmctrl"]
fn the_close_button_keeps_the_last_save() {
    let mut window = Window::open("exit_close_button", 0, &["--render-level", "basic"]);
    window.wait_for_saves();

    let close = window.command("wmctrl").args(["-c", GAME]).status();
    assert!(close.expect("wmctrl runs").success());

    assert!(window.wait_for_end().success());
    window.last_frame();
}

#[test]
#[ignore = "needs Xvfb, metacity and wmctrl"]
fn a_quit_in_a_frame_keeps_the_save_of_that_frame() {
    let mut window = Window::open("exit_quit_frame", 5, &["--render-level", "basic"]);

    assert!(window.wait_for_end().success());
    assert_eq!(window.last_frame(), 5);
}

#[test]
#[ignore = "needs Xvfb, metacity and wmctrl"]
fn a_quit_in_an_rpc_step_keeps_the_last_save() {
    let quit_frame = 300;
    let options = ["--rpc", "--render-level", "basic"];
    let mut window = Window::open("exit_quit_rpc", quit_frame, &options);
    window.wait_for_saves();
    let before = window.saved_frames()[0].expect("a save");
    assert!(before < u64::from(quit_frame), "the step came too late");

    let mut step = window.command(env!("CARGO_BIN_EXE_phi"));
    step.args(["rpc", "--project"])
        .arg(&window.project)
        .args(["step", "300"]);
    // The game can close before the answer arrives.
    step.output().expect("phi rpc runs");

    assert!(window.wait_for_end().success());
    assert!(window.last_frame() >= u64::from(quit_frame));
}

#[test]
#[ignore = "needs Xvfb, metacity, wmctrl and xdotool"]
fn a_graphics_failure_keeps_the_last_save() {
    let mut window = Window::open("exit_graphics", 0, &["--render-level", "basic"]);
    window.wait_for_saves();

    // The renderer cannot draw to a window that another program destroyed.
    let mut destroy = window.command("xdotool");
    destroy.args(["search", "--name", GAME, "windowclose"]);
    assert!(destroy.status().expect("xdotool runs").success());

    assert!(
        !window.wait_for_end().success(),
        "the game reports the failure"
    );
    window.last_frame();
}
