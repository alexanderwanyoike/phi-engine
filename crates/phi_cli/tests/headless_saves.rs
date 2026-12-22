//! A run with no window keeps its saves in memory. Each test gives phi a user folder of its own
//! that already has a save, so a run that used the files would change them.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
use fixture_copy::fresh_copy;
use fixture_files::{files_in, remove_old};

/// The fixture game saves twelve slots in each frame.
const GAME: &str = "saves_at_exit";
const SAVE: &str = r#"{ "phi_save": 1, "version": 1, "data": { "frame": 40, "filler": "" } }"#;

struct Run {
    user_folder: PathBuf,
    project: PathBuf,
}

impl Run {
    fn new(name: &str) -> Self {
        let user_folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        remove_old(&user_folder);
        let games = data_folder(&user_folder).join("phi/games");
        let slot = games.join(GAME).join("saves/progress");
        fs::create_dir_all(&slot).expect("the folder of the save");
        fs::write(slot.join("a.json"), SAVE).expect("the save");
        Self {
            user_folder,
            project: fresh_copy(GAME, name),
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_phi"));
        command
            .env("HOME", &self.user_folder)
            .env("XDG_DATA_HOME", data_folder(&self.user_folder))
            .env("APPDATA", data_folder(&self.user_folder))
            .arg("run")
            .arg(&self.project);
        command
    }

    fn assert_the_player_has_only_the_old_save(&self) {
        let data = data_folder(&self.user_folder);
        let file = "phi/games/saves_at_exit/saves/progress/a.json";
        assert_eq!(files_in(&data), [file]);
        assert_eq!(fs::read_to_string(data.join(file)).unwrap(), SAVE);
    }
}

/// The data folder of a user whose home folder is `home`, as `Run::command` sets it.
fn data_folder(home: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        home.join("data")
    }
}

#[test]
fn a_screenshot_run_changes_no_save_of_the_player() {
    let run = Run::new("headless_saves_screenshot");
    let mut command = run.command();
    command
        .arg("--screenshot")
        .arg(run.user_folder.join("picture.png"))
        .args(["--frames", "3", "--render-level", "basic"]);

    let output = command.output().expect("the phi binary runs");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stderr: {stderr}");
    run.assert_the_player_has_only_the_old_save();
}

/// Sends one tool call to an MCP run and gives its reply after the end of the run.
fn call_tool(command: &mut Command, tool: &str, arguments: &Value) -> String {
    let mut child = command
        .arg("--mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the phi binary runs");
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    });
    let mut input = child.stdin.take().expect("the MCP input");
    writeln!(input, "{request}").expect("the MCP request");
    drop(input);

    let output = child.wait_with_output().expect("the end of the MCP run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stderr: {stderr}");
    String::from_utf8(output.stdout).expect("the reply is text")
}

#[test]
fn an_mcp_run_changes_no_save_of_the_player() {
    let run = Run::new("headless_saves_mcp");
    let reply = call_tool(
        &mut run.command(),
        "playtest_step_frames",
        &json!({ "count": 3 }),
    );
    assert!(reply.contains("stepped"), "{reply}");
    run.assert_the_player_has_only_the_old_save();
}
