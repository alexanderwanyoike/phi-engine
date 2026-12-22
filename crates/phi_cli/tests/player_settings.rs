//! Tests which runs of `phi run` read and write the settings file of the player. Each test gives
//! phi a user folder of its own, so no test reads or changes the real files of the user.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

#[path = "support/fixture_copy.rs"]
mod fixture_copy;
#[path = "support/fixture_files.rs"]
mod fixture_files;
use fixture_copy::fresh_copy;
use fixture_files::{files_in, remove_old};

/// The project name in the `phi.toml` of the `screenshot_ok` fixture.
const GAME: &str = "screenshot_ok";

struct Run {
    user_folder: PathBuf,
    settings_file: PathBuf,
    project: PathBuf,
}

impl Run {
    /// A copy of the fixture game for the test `name`, and a user folder with `settings` as the
    /// settings file of its player.
    fn new(name: &str, settings: &str) -> Self {
        let user_folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        remove_old(&user_folder);
        let game_folder = config_folder(&user_folder)
            .join("phi")
            .join("games")
            .join(GAME);
        fs::create_dir_all(&game_folder).expect("the settings folder");
        let settings_file = game_folder.join("settings.toml");
        fs::write(&settings_file, settings).expect("the settings file");
        Self {
            user_folder,
            settings_file,
            project: fresh_copy(GAME, name),
        }
    }

    /// Adds a table to the `phi.toml` of the game.
    fn add_to_manifest(&self, table: &str) {
        let manifest = self.project.join("phi.toml");
        let text = fs::read_to_string(&manifest).expect("phi.toml");
        fs::write(&manifest, format!("{text}\n{table}\n")).expect("the changed phi.toml");
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_phi"));
        command
            .env("HOME", &self.user_folder)
            .env("XDG_CONFIG_HOME", config_folder(&self.user_folder))
            .env("XDG_DATA_HOME", self.user_folder.join("data"))
            .env("APPDATA", config_folder(&self.user_folder))
            // The tests look for warnings, so the level of the shell must not hide them.
            .env("RUST_LOG", "warn")
            .arg("run")
            .arg(&self.project);
        command
    }

    fn screenshot(&self, options: &[&str]) -> (Output, PathBuf) {
        let picture = self.user_folder.join("picture.png");
        let output = self
            .command()
            .arg("--screenshot")
            .arg(&picture)
            .args(["--frames", "3"])
            .args(options)
            .output()
            .expect("the phi binary runs");
        (output, picture)
    }

    /// The log of a run that cannot open its window, because it has no display. On macOS and
    /// Windows the run opens a real window and waits for a person.
    #[cfg(target_os = "linux")]
    fn window_error(&self, options: &[&str]) -> String {
        let output = self
            .command()
            .args(options)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()
            .expect("the phi binary runs");
        let stderr = stderr(&output);
        assert!(!output.status.success(), "{options:?}: {stderr}");
        stderr
    }

    fn settings_text(&self) -> String {
        fs::read_to_string(&self.settings_file).expect("the settings file")
    }

    /// Starts an MCP run, calls the tools in their order and gives the result of each one.
    fn mcp_results(&self, options: &[&str], calls: &[(&str, Value)]) -> Vec<Value> {
        let mut child = self
            .command()
            .arg("--mcp")
            .args(options)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the phi binary runs");
        let mut input = child.stdin.take().expect("the MCP input");
        for (tool, arguments) in calls {
            let request = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": tool, "arguments": arguments }
            });
            writeln!(input, "{request}").expect("the MCP request");
        }
        drop(input);
        let output = child.wait_with_output().expect("the end of the MCP run");
        assert!(output.status.success(), "stderr: {}", stderr(&output));
        let replies = serde_json::Deserializer::from_slice(&output.stdout).into_iter::<Value>();
        let results: Vec<_> = replies
            .map(|reply| {
                let reply = reply.expect("a JSON reply");
                let text = reply["result"]["content"][0]["text"]
                    .as_str()
                    .unwrap_or_else(|| panic!("no result text in {reply}"));
                serde_json::from_str(text).expect("a JSON result")
            })
            .collect();
        assert_eq!(results.len(), calls.len(), "one reply for each call");
        results
    }

    /// The render level that an MCP run asks for.
    fn mcp_level(&self, options: &[&str]) -> Value {
        self.mcp_results(options, &[("render_level", json!({}))])[0]["requested"].clone()
    }
}

/// The configuration folder of a user whose home folder is `home`, as `Run::command` sets it.
fn config_folder(home: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library/Preferences")
    } else {
        home.join("config")
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_screenshot_run_ignores_a_bad_settings_file_of_the_player() {
    let run = Run::new("player_settings_bad_file", "[display\n");
    let (output, picture) = run.screenshot(&[]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert!(picture.is_file(), "no picture at {}", picture.display());
}

#[cfg(target_os = "linux")]
#[test]
fn a_window_run_goes_on_with_a_bad_settings_file_and_logs_the_field_and_the_line() {
    let run = Run::new("player_settings_window", "[display]\nvsnyc = false\n");
    for options in [&[][..], &["--rpc"]] {
        let stderr = run.window_error(options);
        for text in [
            &run.settings_file.display().to_string(),
            "line 2",
            "unknown field `vsnyc`",
            // The run stops only because it has no display.
            "event loop",
        ] {
            assert!(stderr.contains(text), "{options:?}, no {text}: {stderr}");
        }
    }
    assert_eq!(run.settings_text(), "[display]\nvsnyc = false\n");
}

#[test]
fn a_run_with_a_saves_folder_uses_the_settings_file_there() {
    let run = Run::new("player_settings_saves_folder", "[display\n");
    run.add_to_manifest("[render]\nlevel = \"standard\"");
    let folder = run.user_folder.join("saves of the agent");
    fs::create_dir_all(&folder).expect("the folder of the agent");
    let file = folder.join("settings.toml");
    fs::write(&file, "[render]\nlevel = \"basic\"\n").expect("the settings file");
    let options = ["--saves", folder.to_str().expect("a path in Unicode")];

    assert_eq!(run.mcp_level(&options), "basic");
    assert_eq!(run.settings_text(), "[display\n");
}

#[cfg(target_os = "linux")]
#[test]
fn a_window_run_with_a_saves_folder_does_not_read_the_settings_of_the_player() {
    let run = Run::new("player_settings_window_folder", "[display\n");
    let folder = run.user_folder.join("saves of the agent");
    fs::create_dir_all(&folder).expect("the folder of the agent");
    let file = folder.join("settings.toml");
    fs::write(&file, "[render\n").expect("the bad settings file");

    let stderr = run.window_error(&["--saves", folder.to_str().expect("a path in Unicode")]);

    assert!(stderr.contains(&file.display().to_string()), "{stderr}");
    let player_file = run.settings_file.display().to_string();
    assert!(!stderr.contains(&player_file), "{stderr}");
}

#[test]
fn an_mcp_run_uses_the_render_level_of_the_game_and_not_of_the_player() {
    let run = Run::new("player_settings_mcp", "[render]\nlevel = \"basic\"\n");
    run.add_to_manifest("[render]\nlevel = \"standard\"");
    assert_eq!(run.mcp_level(&[]), "standard");
}

/// Each tool that can write a file of the player, with a change of the settings before the save.
fn calls_that_save() -> Vec<(&'static str, Value)> {
    let save = json!({ "file": "score", "version": 1, "data": { "best": 12 } });
    vec![
        ("settings_set", json!({ "text_scale": 1.5 })),
        ("settings_save", json!({})),
        ("saves_write", save),
        ("saves_delete", json!({ "file": "score" })),
        ("settings_reset", json!({})),
        ("settings_save", json!({})),
        ("settings_state", json!({})),
    ]
}

#[test]
fn an_mcp_run_that_saves_the_settings_changes_no_file_of_the_player() {
    let settings = "[ui]\ntext_scale = 2\n";
    let run = Run::new("player_settings_agent", settings);
    let files = files_in(&run.user_folder);

    let results = run.mcp_results(&[], &calls_that_save());

    let last = results.last().expect("the state");
    assert_eq!(last["save_state"], json!({ "state": "saved" }));
    assert_eq!(files_in(&run.user_folder), files);
    assert_eq!(run.settings_text(), settings);
}

#[test]
fn an_mcp_run_with_a_saves_folder_saves_the_settings_there_for_the_next_run() {
    let settings = "[ui]\ntext_scale = 2\n";
    let run = Run::new("player_settings_agent_folder", settings);
    let mut files = files_in(&run.user_folder);
    let folder = run.user_folder.join("saves of the agent");
    let options = ["--saves", folder.to_str().expect("a path in Unicode")];
    let set = ("settings_set", json!({ "text_scale": 1.5 }));

    run.mcp_results(&options, &[set, ("settings_save", json!({}))]);

    let text = fs::read_to_string(folder.join("settings.toml")).expect("the settings");
    assert!(text.contains("text_scale = 1.5"), "{text}");
    let state = &run.mcp_results(&options, &[("settings_state", json!({}))])[0];
    assert_eq!(state["settings"]["ui"]["text_scale"], 1.5);
    assert_eq!(state["save_state"], json!({ "state": "none" }));
    files.push("saves of the agent/settings.toml".to_owned());
    files.sort();
    assert_eq!(files_in(&run.user_folder), files);
    assert_eq!(run.settings_text(), settings);
}

#[test]
fn the_render_level_option_sets_the_level_of_a_headless_run() {
    let run = Run::new("player_settings_option", "[render]\nlevel = \"standard\"\n");
    run.add_to_manifest("[render]\nlevel = \"standard\"");
    assert_eq!(run.mcp_level(&["--render-level", "basic"]), "basic");

    // With no GPU, a run that asks for a GPU level warns that it uses Basic.
    let has_warning = |options: &[&str]| {
        let mut command = run.command();
        let output = command
            .env("WGPU_BACKEND", "webgpu")
            .arg("--screenshot")
            .arg(run.user_folder.join("level.png"))
            .args(["--frames", "3"])
            .args(options)
            .output()
            .expect("the phi binary runs");
        assert!(output.status.success(), "stderr: {}", stderr(&output));
        stderr(&output).contains("GPU unavailable")
    };
    assert!(has_warning(&[]));
    assert!(!has_warning(&["--render-level", "basic"]));
}
