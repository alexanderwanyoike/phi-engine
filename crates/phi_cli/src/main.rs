//! Unified `phi` CLI & game runner:
//!   phi run <project_dir> [--screenshot out.png] [--frames N] [--size WxH] [--mcp] [--rpc]
//!   phi new <dir> [--template <name>] | phi new --list
//!   phi rpc [--project <project_dir>] <state|list|export|export-prefab|bloom|saturation|fog|sky|mesh-material|vsync|frame-limit|window-mode|graphics|set-graphics|capture|step|play-clip|clip-state|set-layer|stop-layer|markers|set-markers|particles-set|particles-clear|particles-emitter|particles-burst|particles-state|effects|mcp-bridge>
//!   phi build --web <project_dir> --out <dir>
//!   phi types [<project_dir>] [--check]
//!   phi asset inspect <file> [--json]
//!   phi --version | phi -V

mod animation_rpc;
mod asset_inspect;
mod asset_report_text;
mod capture_rpc;
mod flags;
mod names_file_error;
mod new_project_error;
mod package_name;
mod particle_rpc;
mod rpc_args;
mod rpc_params;
mod rpc_request_error;
mod screenshot_size;
mod templates;
mod types_args;
mod unknown_command;
mod web_build;

use std::path::{Path, PathBuf};

use flags::Flags;
use phi_engine::render::RenderPreference;
use phi_engine::{
    check_names_file, run_project_with_level, write_names_file, NamesFileState, RunMode, NAMES_FILE,
};
use phi_mcp::McpProxy;
use phi_rpc::{GameLock, RpcClient, RpcSession};
use rpc_args::{check_rpc_flags, rpc_command, split_project};
use rpc_request_error::RpcRequestError;
use screenshot_size::parse_screenshot_size;
use types_args::TypesArgs;
use unknown_command::unknown_command_line;

const USAGE: &str = "Phi Engine CLI\n\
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
     \tphi --help | phi -h                 Show this help\n\
     \n\
     Run Options:\n\
     \t--screenshot <path.png>             Render a headless GPU frame and exit\n\
     \t--frames <N>                        Simulation frames before screenshot (default: 100).\n\
     \t                                    Each frame waits for the loads that Assets.preload holds\n\
     \t--size <WIDTHxHEIGHT>               Screenshot size (default: the window size in phi.toml)\n\
     \t--render-level <auto|full|standard|basic>  Set the maximum rendering level\n\
     \t--mcp                               Run as embedded headless MCP server over stdio\n\
     \t--rpc                               Let `phi rpc` control the game (off by default)\n\
     \n\
     RPC Subcommands:\n\
     \tstate | list | export | bloom <v> | saturation <v> | fog <density> | vsync <on|off>\n\
     \tsky gradient | sky <path.mat> [--params '<json>']\n\
     \tsky-light <diffuse.ktx2> <specular.ktx2> | sky-light none\n\
     \tmesh-material <id> '<json>'\n\
     \texport-prefab <path.pfb> <instance id>\n\
     \tframe-limit <n> | window-mode <windowed|borderless|fullscreen> | render-level [level] | render-stats | render-textures | fonts | capture [name.png] [--render-texture <name>]\n\
     \tgraphics | set-graphics <json> | step <n> | mcp-bridge\n\
     \tplay-clip <id> <clip> [--from <file>] [--time <s>] [--speed <x>] [--crossfade <s>] [--loop] [--layer <layer>]\n\
     \tclip-state <id>\n\
     \tset-layer <id> <layer> [--bones <bone,bone>] [--weight <0 to 1>]\n\
     \tstop-layer <id> <layer> [--crossfade <s>]\n\
     \tmarkers <id>\n\
     \tset-markers <id> <clip> '<json>' [--from <file>]\n\
     \tparticles-set <id> [--effect <path>] [--play | --stop] [--tint r,g,b,a] [--seed n] [--despawn-when-done] [--reset]\n\
     \tparticles-emitter <id> <emitter> [--set '<json>'] [--reset]\n\
     \tparticles-clear <id> | particles-burst <id> <emitter> <count> | particles-state <id> | effects";

const RUN_FLAGS: Flags = Flags {
    values: &["--screenshot", "--frames", "--size", "--render-level"],
    switches: &["--mcp", "--rpc"],
};

const NEW_FLAGS: Flags = Flags {
    values: &["--template"],
    switches: &["--list"],
};

/// Prints the line of an unknown flag and exits, with no usage, as for an unknown command.
fn refuse_unknown_flags(check: Result<(), String>) {
    if let Err(line) = check {
        eprintln!("{line}");
        std::process::exit(1);
    }
}

/// The flags of a command that takes all its arguments.
fn check_flags(flags: &Flags, args: &[String]) -> Result<(), String> {
    flags.check(args.iter().map(String::as_str))
}

fn print_usage() {
    eprintln!("{USAGE}");
}

fn handle_run(args: &[String]) {
    let Some(project_dir) = args.first() else {
        eprintln!("Missing <project_dir>. Example: phi run examples/neon_survivors");
        std::process::exit(1);
    };

    refuse_unknown_flags(check_flags(&RUN_FLAGS, &args[1..]));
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
    refuse_unknown_flags(check_flags(&NEW_FLAGS, args));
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
    refuse_unknown_flags(check_rpc_flags(cmd, &rest[1..]));
    // No request means the MCP bridge.
    let request = (cmd != "mcp-bridge").then(|| {
        rpc_command(cmd, &rest[1..]).unwrap_or_else(|error| {
            eprintln!("{error}");
            if !matches!(error, RpcRequestError::UnknownCommand(_)) {
                print_usage();
            }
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
    refuse_unknown_flags(check_flags(&web_build::WebBuildArgs::FLAGS, args));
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
    refuse_unknown_flags(check_flags(&TypesArgs::FLAGS, args));
    let args = TypesArgs::parse(args).unwrap_or_else(|message| {
        eprintln!("{message}\nUsage: phi types [<project_dir>] [--check]");
        std::process::exit(1);
    });
    let report = if args.check {
        check_names_file(&args.project)
    } else {
        write_names_file(&args.project)
    };
    let state = report.map(|report| {
        for warning in &report.warnings {
            eprintln!("warning: {warning}");
        }
        report.state
    });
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
    refuse_unknown_flags(check_flags(&Flags::NONE, args));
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
            refuse_unknown_flags(check_flags(&asset_inspect::FLAGS, &args[1..]));
            if let Err(error) = asset_inspect::run(&args[1..]) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        // Not in the usage text, because only scripts/build-web-engine.sh runs it.
        "build-web-engine" => handle_build_web_engine(&args[1..]),
        "--version" | "-V" => println!("phi {}", env!("CARGO_PKG_VERSION")),
        "--help" | "-h" => println!("{USAGE}"),
        _ => {
            eprintln!("{}", unknown_command_line(sub));
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_value_flag_does_not_take_a_flag_as_its_value() {
        let args = ["--screenshot", "--frames", "3"].map(String::from);
        let RunMode::Screenshot {
            output_path,
            frames,
            ..
        } = run_mode(&args).unwrap()
        else {
            panic!("not a screenshot run");
        };
        assert_eq!(output_path, PathBuf::from("phi_frame.png"));
        assert_eq!(frames, 3);
    }

    #[test]
    fn the_rpc_option_opens_a_window_that_phi_rpc_can_control() {
        let mode = run_mode(&["--rpc".to_owned()]).unwrap();
        assert!(matches!(mode, RunMode::WindowedWithRpc), "{mode:?}");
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
}
