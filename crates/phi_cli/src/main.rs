//! Unified `phi` CLI & game runner:
//!   phi run <project_dir> [--screenshot out.png] [--frames N] [--size WxH] [--mcp] [--rpc]
//!   phi new <dir> [--template <name>] | phi new --list
//!   phi rpc [--project <project_dir>] <state|list|export|bloom|saturation|fog|vsync|frame-limit|window-mode|graphics|set-graphics|capture|step|play-clip|clip-state|mcp-bridge>
//!   phi build --web <project_dir> --out <dir>
//!   phi types [<project_dir>] [--check]
//!   phi asset inspect <file> [--json]
//!   phi --version | phi -V

mod animation_rpc;
mod asset_inspect;
mod asset_report_text;
mod names_file_error;
mod new_project_error;
mod package_name;
mod rpc_request_error;
mod screenshot_size;
mod templates;
mod types_args;
mod web_build;

use std::path::{Path, PathBuf};

use phi_engine::render::{RenderPreference, WindowMode};
use phi_engine::{
    check_names_file, run_project_with_level, write_names_file, NamesFileState, RunMode, NAMES_FILE,
};
use phi_mcp::McpProxy;
use phi_rpc::{GameLock, RpcClient, RpcSession};
use rpc_request_error::RpcRequestError;
use screenshot_size::parse_screenshot_size;
use serde_json::json;
use types_args::TypesArgs;

fn print_usage() {
    eprintln!(
        "Phi Engine CLI\n\
         \n\
         Usage:\n\
         \tphi run <project_dir> [options]     Run a Phi game project (phi.toml)\n\
         \tphi new <dir> [--template <name>]   Make a project from a template (default: 2d)\n\
         \tphi new --list                      List the templates\n\
         \tphi rpc [--project <dir>] <cmd>     Control a game that uses --rpc (default: this directory)\n\
         \tphi build --web <dir> --out <out>   Make the static files of a web game in <out>\n\
         \tphi types [<dir>] [--check]         Write the names of the project to phi-names.d.ts\n\
         \tphi asset inspect <file> [--json]   Inspect a glTF model file\n\
         \tphi --version | phi -V              Show the version of phi\n\
         \n\
         Run Options:\n\
         \t--screenshot <path.png>             Render a headless GPU frame and exit\n\
         \t--frames <N>                        Simulation frames before screenshot (default: 100)\n\
         \t--size <WIDTHxHEIGHT>               Screenshot size (default: the window size in phi.toml)\n\
         \t--render-level <auto|full|standard|basic>  Set the maximum rendering level\n\
         \t--mcp                               Run as embedded headless MCP server over stdio\n\
         \t--rpc                               Let `phi rpc` control the game (off by default)\n\
         \n\
         RPC Subcommands:\n\
         \tstate | list | export | bloom <v> | saturation <v> | fog <density> | vsync <on|off>\n\
         \tframe-limit <n> | window-mode <windowed|borderless|fullscreen> | render-level [level] | render-stats | capture [name.png]\n\
         \tgraphics | set-graphics <json> | step <n> | mcp-bridge\n\
         \tplay-clip <id> <clip> [--from <file>] [--time <s>] [--speed <x>] [--crossfade <s>] [--loop]\n\
         \tclip-state <id>"
    );
}

fn handle_run(args: &[String]) {
    let Some(project_dir) = args.first() else {
        eprintln!("Missing <project_dir>. Example: phi run examples/neon_survivors");
        std::process::exit(1);
    };

    let mode = run_mode(&args[1..]).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    let level = run_level(&args[1..]).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    if let Err(err) = run_project_with_level(project_dir, mode, level) {
        eprintln!("Error running project '{project_dir}': {err}");
        std::process::exit(1);
    }
}

fn run_level(args: &[String]) -> Result<Option<RenderPreference>, String> {
    let mut options = args
        .iter()
        .enumerate()
        .filter(|(_, arg)| arg.as_str() == "--render-level");
    let Some((index, _)) = options.next() else {
        return Ok(None);
    };
    if options.next().is_some() {
        return Err("give --render-level only one time".to_string());
    }
    args.get(index + 1)
        .ok_or_else(|| "--render-level needs a value".to_string())?
        .parse::<RenderPreference>()
        .map(Some)
        .map_err(|error| error.to_string())
}

fn run_mode(args: &[String]) -> Result<RunMode, String> {
    Ok(if args.iter().any(|a| a == "--mcp") {
        RunMode::McpStdio
    } else if let Some(pos) = args.iter().position(|a| a == "--screenshot") {
        let output_path = args
            .get(pos + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("phi_frame.png"));
        let frames = args
            .iter()
            .position(|a| a == "--frames")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse().ok())
            .unwrap_or(100);
        let size = args
            .iter()
            .position(|a| a == "--size")
            .map(|i| parse_screenshot_size(args.get(i + 1).map_or("", String::as_str)))
            .transpose()?;
        RunMode::Screenshot {
            output_path,
            frames,
            size,
        }
    } else if args.iter().any(|a| a == "--rpc") {
        RunMode::WindowedWithRpc
    } else {
        RunMode::Windowed
    })
}

fn handle_new(args: &[String]) {
    if args.iter().any(|arg| arg == "--list") {
        if args.len() > 1 {
            eprintln!("--list takes no other arguments\nUsage: phi new --list");
            std::process::exit(1);
        }
        match templates::list() {
            Ok(list) => {
                for info in list {
                    println!("{:<6} {}", info.name, info.description);
                }
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
        return;
    }
    let (target, template) = match new_project_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("{message}\nUsage: phi new <dir> [--template <name>] | phi new --list");
            std::process::exit(1);
        }
    };
    if let Err(err) = templates::create(&target, &template) {
        eprintln!("Could not make the project: {err}");
        std::process::exit(1);
    }
    let folder = target.display().to_string();
    let cd_folder = if folder.contains(char::is_whitespace) {
        format!("\"{folder}\"")
    } else {
        folder.clone()
    };
    let (yarn_hint, install_yarn) = if which::which("yarn").is_ok() {
        ("", "")
    } else {
        (
            "Yarn is not on PATH.\n",
            "  Install Node.js from https://nodejs.org\n  npm install --global yarn\n",
        )
    };
    println!(
        "Made {folder} from the {template} template.\n{yarn_hint}Next steps:\n{install_yarn}  cd {cd_folder}\n  yarn install\n  phi run ."
    );
}

fn new_project_args(args: &[String]) -> Result<(PathBuf, String), String> {
    let mut target = None;
    let mut template = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--template" => {
                let name = rest.next().ok_or("--template needs a name")?;
                if template.replace(name.clone()).is_some() {
                    return Err("give --template only one time".to_string());
                }
            }
            option if option.starts_with("--") => return Err(format!("unknown option {option}")),
            folder => {
                if target.replace(PathBuf::from(folder)).is_some() {
                    return Err("give only one folder".to_string());
                }
            }
        }
    }
    let target = target.ok_or("give the folder of the new project")?;
    Ok((
        target,
        template.unwrap_or_else(|| templates::DEFAULT_TEMPLATE.to_string()),
    ))
}

/// Separates `--project <dir>` from the other arguments of `phi rpc`.
fn split_project(args: &[String]) -> Result<(&Path, Vec<&str>), String> {
    let mut rest: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(index) = rest.iter().position(|&arg| arg == "--project") else {
        return Ok((Path::new("."), rest));
    };
    let dir = match rest.get(index + 1) {
        Some(&dir) if !dir.starts_with("--") => dir,
        _ => return Err("--project needs a folder".to_string()),
    };
    rest.drain(index..=index + 1);
    if rest.contains(&"--project") {
        return Err("give --project only one time".to_string());
    }
    Ok((Path::new(dir), rest))
}

/// Returns the RPC method and parameters for a `phi rpc` command.
fn rpc_request(
    cmd: &str,
    arg: Option<&str>,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let number = |default: f32| arg.and_then(|s| s.parse::<f32>().ok()).unwrap_or(default);
    use RpcRequestError::InvalidArguments;
    Ok(match cmd {
        "state" => ("engine.state", json!({})),
        "list" => ("scene.list", json!({})),
        "export" => ("scene.export", json!({})),
        "bloom" => (
            "render.post_process",
            json!({ "bloom_intensity": number(0.55) }),
        ),
        "saturation" => ("render.post_process", json!({ "saturation": number(1.25) })),
        "fog" => {
            let density: f32 = arg
                .ok_or(InvalidArguments)?
                .parse()
                .map_err(|_| InvalidArguments)?;
            ("render.environment", json!({ "fog_density": density }))
        }
        // Without a name, the server uses its default name.
        "capture" => (
            "render.capture",
            arg.map_or(json!({}), |name| json!({ "file_name": name })),
        ),
        "vsync" => {
            let vsync = match arg.ok_or(InvalidArguments)? {
                "on" => true,
                "off" => false,
                _ => return Err(InvalidArguments),
            };
            ("render.set_display", json!({ "vsync": vsync }))
        }
        "window-mode" => {
            let mode: WindowMode = serde_json::from_value(json!(arg.ok_or(InvalidArguments)?))
                .map_err(|_| InvalidArguments)?;
            ("render.set_display", json!({ "window_mode": mode }))
        }
        "render-stats" if arg.is_none() => ("render.stats", json!({})),
        "graphics" if arg.is_none() => ("render.graphics", json!({})),
        "set-graphics" => {
            let patch: serde_json::Value =
                serde_json::from_str(arg.ok_or(RpcRequestError::MissingGraphics)?)?;
            if !patch.is_object() {
                return Err(RpcRequestError::GraphicsObject);
            }
            ("render.set_graphics", patch)
        }
        "render-level" => (
            "render.level",
            match arg {
                Some(value) => {
                    json!({ "level": value.parse::<RenderPreference>().map_err(|_| InvalidArguments)? })
                }
                None => json!({}),
            },
        ),
        "frame-limit" => {
            let limit: u32 = arg
                .ok_or(InvalidArguments)?
                .parse()
                .map_err(|_| InvalidArguments)?;
            ("render.set_display", json!({ "frame_limit": limit }))
        }
        "step" => {
            let count: u32 = arg.and_then(|s| s.parse().ok()).unwrap_or(1);
            ("playtest.step", json!({ "count": count }))
        }
        _ => return Err(InvalidArguments),
    })
}

fn rpc_command(
    command: &str,
    args: &[&str],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    match command {
        "play-clip" | "clip-state" => animation_rpc::request(command, args),
        _ => rpc_request(command, args.first().copied()),
    }
}

/// Reads the session of the game that uses RPC for this project.
fn find_session(project_dir: &Path) -> Result<RpcSession, String> {
    // A different program can use the port of a game that stopped. Only a game holds the lock.
    match GameLock::is_held(project_dir) {
        Ok(true) => {}
        Ok(false) => return Err(format!("No game uses RPC for {}", project_dir.display())),
        Err(err) => return Err(format!("Could not check the game lock: {err}")),
    }
    RpcSession::load(project_dir)
        .map_err(|err| format!("Found no RPC session in {}: {err}", project_dir.display()))
}

fn handle_rpc(args: &[String]) {
    let (project_dir, rest) = split_project(args).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    let Some(&cmd) = rest.first() else {
        print_usage();
        std::process::exit(1);
    };
    // No request means the MCP bridge.
    let request = (cmd != "mcp-bridge").then(|| {
        rpc_command(cmd, &rest[1..]).unwrap_or_else(|error| {
            eprintln!("{error}");
            print_usage();
            std::process::exit(1);
        })
    });

    let session = find_session(project_dir).unwrap_or_else(|err| {
        eprintln!("{err}\nStart the game with: phi run <project_dir> --rpc");
        std::process::exit(1);
    });

    let Some((method, params)) = request else {
        match McpProxy::connect(&session) {
            Ok(mut proxy) => {
                if let Err(err) = proxy.run_stdio() {
                    eprintln!("MCP bridge error: {err}");
                    std::process::exit(1);
                }
            }
            Err(err) => {
                eprintln!("Failed to connect to the game at {}: {err}", session.addr);
                std::process::exit(1);
            }
        }
        return;
    };

    let mut client = match RpcClient::connect(&session) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to connect to the game at {}: {err}", session.addr);
            std::process::exit(1);
        }
    };

    let response = client.call(method, params);

    match response {
        Ok(val) => println!(
            "{}",
            serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string())
        ),
        Err(err) => {
            eprintln!("RPC error: {err}");
            std::process::exit(1);
        }
    }
}

fn handle_build(args: &[String]) {
    let args = web_build::WebBuildArgs::parse(args).unwrap_or_else(|message| {
        eprintln!("{message}\nUsage: phi build --web <project_dir> --out <dir>");
        std::process::exit(1);
    });
    if let Err(err) = web_build::build(&args) {
        eprintln!("The web build failed: {err}");
        std::process::exit(1);
    }
}

fn handle_types(args: &[String]) {
    let args = TypesArgs::parse(args).unwrap_or_else(|message| {
        eprintln!("{message}\nUsage: phi types [<project_dir>] [--check]");
        std::process::exit(1);
    });
    let state = if args.check {
        check_names_file(&args.project)
    } else {
        write_names_file(&args.project)
    };
    match state {
        Ok(NamesFileState::Current) => println!("{NAMES_FILE} is current."),
        Ok(NamesFileState::NotTypeScript) => {
            println!("The scripts entry is not TypeScript, so the project needs no {NAMES_FILE}.")
        }
        Ok(state) if args.check => {
            if let Err(error) = names_file_error::NamesFileError::check(state) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        Ok(NamesFileState::Stale | NamesFileState::Missing) => println!("Wrote {NAMES_FILE}."),
        Err(err) => {
            eprintln!("Could not make {NAMES_FILE}: {err}");
            std::process::exit(1);
        }
    }
}

fn handle_build_web_engine(args: &[String]) {
    let [out] = args else {
        eprintln!("Usage: phi build-web-engine <dir>");
        std::process::exit(1);
    };
    if let Err(err) = web_build::build_engine_files(Path::new(out)) {
        eprintln!("The engine build failed: {err}");
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        std::process::exit(1);
    };

    match sub {
        "run" => handle_run(&args[1..]),
        "new" => handle_new(&args[1..]),
        "rpc" => handle_rpc(&args[1..]),
        "build" => handle_build(&args[1..]),
        "types" => handle_types(&args[1..]),
        "asset" => {
            if let Err(error) = asset_inspect::run(&args[1..]) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        // Not in the usage text, because only scripts/build-web-engine.sh runs it.
        "build-web-engine" => handle_build_web_engine(&args[1..]),
        "--version" | "-V" => println!("phi {}", env!("CARGO_PKG_VERSION")),
        _ => {
            print_usage();
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_stats_command_uses_the_rpc_method() {
        assert_eq!(
            rpc_request("render-stats", None).ok(),
            Some(("render.stats", json!({})))
        );
        assert!(rpc_request("render-stats", Some("extra")).is_err());
    }

    #[test]
    fn render_textures_command_uses_the_rpc_method() {
        assert_eq!(
            rpc_command("render-textures", &[]).unwrap(),
            ("render.textures", json!({}))
        );
        assert!(rpc_command("render-textures", &["extra"]).is_err());
    }

    #[test]
    fn capture_command_can_select_a_named_texture() {
        for (args, params) in [
            (vec![], json!({})),
            (vec!["main.png"], json!({"file_name":"main.png"})),
            (
                vec!["--render-texture", "map"],
                json!({"render_texture":"map"}),
            ),
            (
                vec!["map.png", "--render-texture", "map"],
                json!({"file_name":"map.png","render_texture":"map"}),
            ),
            (
                vec!["--render-texture", "map", "map.png"],
                json!({"file_name":"map.png","render_texture":"map"}),
            ),
        ] {
            assert_eq!(
                rpc_command("capture", &args).unwrap(),
                ("render.capture", params)
            );
        }
        for args in [
            vec!["--render-texture"],
            vec!["--render-texture", ""],
            vec!["--render-texture", "--other"],
            vec!["--render-texture", "map", "--render-texture", "other"],
            vec!["map.png", "other.png"],
            vec!["--other", "map"],
        ] {
            assert!(rpc_command("capture", &args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn a_normal_run_does_not_open_a_port() {
        let mode = run_mode(&[]).unwrap();
        assert!(matches!(mode, RunMode::Windowed), "{mode:?}");
        let mode = RunMode::default();
        assert!(matches!(mode, RunMode::Windowed), "{mode:?}");
    }

    #[test]
    fn a_run_can_choose_a_lower_render_level() {
        use phi_engine::render::RenderPreference;
        let args = [String::from("--render-level"), String::from("standard")];
        assert_eq!(run_level(&args), Ok(Some(RenderPreference::Standard)));
        assert_eq!(run_level(&[]), Ok(None));
        assert!(run_level(&[String::from("--render-level")]).is_err());
        assert!(run_level(&[String::from("--render-level"), String::from("unknown")]).is_err());
    }

    #[test]
    fn the_rpc_option_opens_a_window_that_phi_rpc_can_control() {
        let mode = run_mode(&["--rpc".to_owned()]).unwrap();
        assert!(matches!(mode, RunMode::WindowedWithRpc), "{mode:?}");
    }

    #[test]
    fn graphics_commands_use_the_graphics_rpc_methods() {
        assert_eq!(
            rpc_request("graphics", None).ok(),
            Some(("render.graphics", json!({})))
        );
        assert_eq!(
            rpc_request("set-graphics", Some(r#"{"fxaa":true,"msaa":1}"#)).ok(),
            Some(("render.set_graphics", json!({"fxaa": true, "msaa": 1})))
        );
        assert!(rpc_request("graphics", Some("extra")).is_err());
        assert!(rpc_request("set-graphics", Some("[]")).is_err());
        assert!(rpc_request("set-graphics", None).is_err());
    }

    #[test]
    fn the_display_commands_change_the_display_settings() {
        assert_eq!(
            rpc_request("vsync", Some("off")).ok(),
            Some(("render.set_display", json!({ "vsync": false })))
        );
        assert_eq!(
            rpc_request("vsync", Some("on")).ok(),
            Some(("render.set_display", json!({ "vsync": true })))
        );
        assert_eq!(
            rpc_request("frame-limit", Some("120")).ok(),
            Some(("render.set_display", json!({ "frame_limit": 120 })))
        );
    }

    #[test]
    fn the_fog_command_changes_the_fog_density() {
        assert_eq!(
            rpc_request("fog", Some("0.04")).ok(),
            Some(("render.environment", json!({ "fog_density": 0.04_f32 })))
        );
        assert!(rpc_request("fog", Some("thick")).is_err());
        assert!(rpc_request("fog", None).is_err());
    }

    #[test]
    fn the_window_mode_command_changes_the_window_mode() {
        for mode in ["windowed", "borderless", "fullscreen"] {
            assert_eq!(
                rpc_request("window-mode", Some(mode)).ok(),
                Some(("render.set_display", json!({ "window_mode": mode })))
            );
        }
        assert!(rpc_request("window-mode", Some("maximized")).is_err());
        assert!(rpc_request("window-mode", None).is_err());
    }

    #[test]
    fn a_display_command_without_a_correct_value_is_not_a_request() {
        assert!(rpc_request("vsync", Some("maybe")).is_err());
        assert!(rpc_request("vsync", None).is_err());
        assert!(rpc_request("frame-limit", Some("fast")).is_err());
    }

    #[test]
    fn the_project_option_can_come_after_the_command() {
        let args: Vec<String> = ["state", "--project", "game"].map(String::from).to_vec();
        let (project_dir, rest) = split_project(&args).unwrap();
        assert_eq!(project_dir, Path::new("game"));
        assert_eq!(rest, ["state"]);
    }

    #[test]
    fn phi_rpc_needs_a_running_game() {
        let project = std::env::temp_dir().join(format!("phi-cli-no-game-{}", std::process::id()));
        std::fs::create_dir_all(&project).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let old = RpcSession {
            addr: listener.local_addr().unwrap(),
            token: phi_rpc::RpcToken::generate().unwrap(),
        };
        old.save(&project).unwrap();
        assert!(
            find_session(&project).is_err(),
            "phi rpc used a session with no game"
        );
        let _ = std::fs::remove_dir_all(&project);
    }

    #[test]
    fn the_project_option_needs_one_value() {
        let without_value: Vec<String> = ["state", "--project"].map(String::from).to_vec();
        assert!(split_project(&without_value).is_err());
        let twice: Vec<String> = ["--project", "a", "state", "--project", "b"]
            .map(String::from)
            .to_vec();
        assert!(split_project(&twice).is_err());
    }
}
