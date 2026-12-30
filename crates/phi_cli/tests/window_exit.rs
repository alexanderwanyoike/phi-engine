//! A game that saves in its last frame keeps the save on each way out of the window host, and a
//! game that cannot draw its first frame goes out with its error. winit needs a display, so each
//! test starts a virtual X11 screen of its own. The tests need Xvfb, metacity and wmctrl, so
//! `cargo test` runs them only on request. CI and a Linux computer run them with
//! `cargo test --workspace --test window_exit -- --ignored --test-threads=1`.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
#[path = "support/running.rs"]
mod running;
#[path = "support/virtual_screen.rs"]
mod virtual_screen;
use fixture_copy::fresh_copy;
use fixture_files::remove_old;
use running::{Running, TIME_LIMIT};
use virtual_screen::VirtualScreen;

const GAME: &str = "saves_at_exit";
const SLOTS: [&str; 12] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];

/// A game window on a virtual screen, with a user folder of its own.
struct Window {
    project: PathBuf,
    game: Running,
    screen: VirtualScreen,
}

impl Window {
    /// Starts a copy of the fixture game that quits at the frame, or that never quits with 0.
    fn open(test: &str, quit_frame: u32, options: &[&str]) -> Self {
        Self::open_on("640x480x24", test, quit_frame, options)
    }

    fn open_on(screen: &str, test: &str, quit_frame: u32, options: &[&str]) -> Self {
        let project = fresh_copy(GAME, test);
        let scene_file = project.join("scenes/main.scn");
        let text = fs::read_to_string(&scene_file).expect("the scene");
        let mut scene: Value = serde_json::from_str(&text).expect("the JSON of the scene");
        scene["entities"][0]["scripts"][0]["props"] = json!({ "quitFrame": quit_frame });
        fs::write(&scene_file, scene.to_string()).expect("the changed scene");

        let screen = VirtualScreen::start(test, screen);
        let game = screen.start_game(&project, options, &[]);
        Self {
            project,
            game,
            screen,
        }
    }

    /// The game can close before the answer arrives, so the result says nothing.
    fn rpc(&self, request: &[&str]) {
        self.screen.rpc(&self.project, request);
    }

    /// The frame in the file of each slot, or nothing for a slot with no file.
    fn saved_frames(&self) -> Vec<Option<u64>> {
        let games = self.screen.user_folder.join("data/phi/games");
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
            let ended = self.game.has_ended();
            if !self.saved_frames().contains(&None) {
                return;
            }
            assert!(!ended, "the game ended before it saved");
            assert!(start.elapsed() < TIME_LIMIT, "the game saved nothing");
            sleep(Duration::from_millis(50));
        }
    }

    fn wait_for_end(&mut self) -> ExitStatus {
        self.game.wait_for_end()
    }

    /// The last frame, which must be in each slot.
    fn last_frame(&self) -> u64 {
        let frames = self.saved_frames();
        let last = frames[0].expect("the first slot has a save");
        assert_eq!(frames, [Some(last); SLOTS.len()], "a slot has an old save");
        last
    }
}

#[test]
#[ignore = "needs Xvfb, metacity and wmctrl"]
fn the_close_button_keeps_the_last_save() {
    let mut window = Window::open("exit_close_button", 0, &["--render-level", "basic"]);
    let _window_manager = window.screen.start_window_manager();
    window.wait_for_saves();

    window.screen.close(GAME, &mut window.game);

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

#[test]
#[ignore = "needs Xvfb and an OpenGL driver"]
fn a_render_texture_above_the_gpu_limit_stops_the_game_with_its_name_and_size() {
    let test = "exit_huge_render_texture";
    let project = fresh_copy("huge_render_texture", test);
    let screen = VirtualScreen::start(test, "640x480x24");

    let status = screen.start_game(&project, &[], &[]).wait_for_end();

    let output = screen.game_output();
    assert_eq!(status.code(), Some(1), "{output}");
    assert!(
        output.contains(
            "render texture \"huge\" in phi.toml has size 65536 by 16, but this GPU permits at most"
        ),
        "{output}"
    );
}
