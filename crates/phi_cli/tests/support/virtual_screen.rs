//! A game on a virtual screen sees the real gamepads of the computer through gilrs, and a window
//! with a window manager can get the focus. So a window test must not run a game that plays a
//! vibration pulse, or it can move a real motor. A test that must play pulses first writes
//! `[input]` with `vibration = 0` in the settings file of its user folder.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use super::fixture_files::remove_old;
use super::running::{Running, TIME_LIMIT};

/// A virtual X11 screen with a user folder of its own.
pub struct VirtualScreen {
    display: String,
    pub user_folder: PathBuf,
    _server: Running,
}

impl VirtualScreen {
    /// The size has the form of Xvfb, for example `640x480x24`.
    pub fn start(test: &str, size_and_depth: &str) -> Self {
        let user_folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        remove_old(&user_folder);
        fs::create_dir_all(&user_folder).expect("the user folder");

        let mut server = Command::new("Xvfb");
        server
            // With a reset, the server forgets its video modes when the last program ends.
            .args(["-displayfd", "1", "-noreset"])
            .args(["-screen", "0", size_and_depth])
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut server = Running(server.spawn().expect("Xvfb starts"));
        let output = server.0.stdout.take().expect("the output of Xvfb");
        let mut number = String::new();
        BufReader::new(output)
            .read_line(&mut number)
            .expect("the number of the screen");
        Self {
            display: format!(":{}", number.trim()),
            user_folder,
            _server: server,
        }
    }

    /// A program that has no access to the screen and the files of the user of this computer.
    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .env("DISPLAY", &self.display)
            .env_remove("WAYLAND_DISPLAY")
            .env("HOME", &self.user_folder)
            .env("XDG_CONFIG_HOME", self.user_folder.join("config"))
            .env("XDG_DATA_HOME", self.user_folder.join("data"))
            // The software driver of OpenGL draws, also on a computer with a GPU.
            .env("WGPU_BACKEND", "gl")
            // The programs find no sound server and no session bus. A session bus would start
            // services that run on after the test.
            .env("XDG_RUNTIME_DIR", &self.user_folder)
            .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
            .env("NO_AT_BRIDGE", "1")
            .env("GIO_USE_VFS", "local")
            .env("GSETTINGS_BACKEND", "memory");
        command
    }

    /// Starts a game of the project folder, with more environment variables.
    pub fn start_game(
        &self,
        project: &Path,
        options: &[&str],
        variables: &[(&str, &Path)],
    ) -> Running {
        let mut game = self.command(env!("CARGO_BIN_EXE_phi"));
        game.arg("run").arg(project).args(options);
        game.envs(variables.iter().copied());
        let output = fs::File::create(self.output_file()).expect("the output file");
        game.stdout(output.try_clone().expect("the output file"));
        game.stderr(output);
        Running(game.spawn().expect("the game starts"))
    }

    /// Sends a request to the game of the project folder.
    pub fn rpc(&self, project: &Path, request: &[&str]) -> Output {
        let mut rpc = self.command(env!("CARGO_BIN_EXE_phi"));
        rpc.args(["rpc", "--project"]).arg(project).args(request);
        rpc.output().expect("phi rpc runs")
    }

    pub fn start_window_manager(&self) -> Running {
        let mut window_manager = self.command("metacity");
        window_manager.arg("--no-composite").stderr(Stdio::null());
        Running(window_manager.spawn().expect("the window manager starts"))
    }

    /// Uses the close button of the window with this title until its game ends.
    pub fn close(&self, title: &str, game: &mut Running) {
        // The first request can come before the window manager knows the window.
        let start = Instant::now();
        while !game.has_ended() {
            assert!(start.elapsed() < TIME_LIMIT, "the game did not close");
            let close = self.command("wmctrl").args(["-c", title]).status();
            close.expect("wmctrl runs");
            sleep(Duration::from_millis(500));
        }
    }

    pub fn game_output(&self) -> String {
        fs::read_to_string(self.output_file()).unwrap_or_default()
    }

    fn output_file(&self) -> PathBuf {
        self.user_folder.join("game.log")
    }
}

impl Drop for VirtualScreen {
    fn drop(&mut self) {
        if thread::panicking() {
            eprintln!("The output of the game:\n{}", self.game_output());
        }
    }
}
