//! Unified `phi` CLI & game runner:
//!   phi run <project_dir> [--screenshot out.png] [--frames N] [--size WxH] [--saves <dir>] [--mcp] [--rpc]
//!   phi new <dir> [--template <name>] | phi new --list
//!   phi rpc [--project <project_dir>] <state|list|tree|set-parent|export|export-prefab|bloom|saturation|fog|sky|mesh-material|vsync|frame-limit|display|window-mode|display-mode|window-size|monitor|confirm-display|revert-display|graphics|set-graphics|capture|step|play-clip|clip-state|set-layer|stop-layer|markers|set-markers|particles-set|particles-clear|particles-emitter|particles-burst|particles-state|effects|audio-state|audio-play|audio-stop|audio-sound-volume|audio-volume|audio-bus|audio-stop-bus|saves-list|saves-read|saves-write|saves-delete|settings-state|settings-set|settings-save|settings-reset|mcp-bridge>
//!   phi build --web <project_dir> --out <dir>
//!   phi types [<project_dir>] [--check]
//!   phi asset inspect <file> [--json]
//!   phi rig make <prefab> --bones <bones> --layers <layers> --mask <layers> [--node <name>]
//!   phi --version | phi -V

mod animation_rpc;
mod arguments;
mod asset_inspect;
mod asset_report_text;
mod audio_rpc;
mod capture_rpc;
mod cloth_rpc;
mod display_rpc;
mod flag;
mod flag_error;
mod names_file_error;
mod new_project_error;
mod package_name;
mod particle_rpc;
mod physics_rpc;
mod ragdoll_rpc;
mod rig_make;
mod rpc_args;
mod rpc_flag;
mod rpc_line;
mod rpc_params;
mod rpc_request_error;
mod run_args;
mod saves_rpc;
mod screenshot_size;
mod settings_rpc;
mod templates;
mod types_args;
mod unknown_command;
mod vibration_rpc;
mod web_build;

use std::path::{Path, PathBuf};

use arguments::{text, Arguments};
use flag::Flag;
use lexopt::Parser;
use phi_engine::{
    check_names_file, run_project_with_options, write_names_file, NamesFileState, NAMES_FILE,
};
use phi_mcp::McpProxy;
use phi_rpc::{GameLock, RpcClient, RpcSession};
use rpc_args::rpc_command;
use rpc_line::RpcLine;
use rpc_request_error::RpcRequestError;
use run_args::RunArgs;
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
     \tphi rig make <prefab> --bones <bone,bone> --layers <layer,layer> --mask <layer,layer> [--node <name>]\n\
     \t                                    Write the first physics_rig of the model of a prefab\n\
     \tphi --version | phi -V              Show the version of phi\n\
     \tphi --help | phi -h                 Show this help\n\
     \n\
     A flag with a value also takes the form --flag=value, such as --frames=3.\n\
     \n\
     Run Options:\n\
     \t--screenshot <path.png>             Render a headless GPU frame and exit\n\
     \t--frames <N>                        Simulation frames before screenshot (default: 100).\n\
     \t                                    Each frame waits for the loads that Assets.preload holds\n\
     \t--size <WIDTHxHEIGHT>               Screenshot size (default: the window size in phi.toml)\n\
     \t--render-level <auto|full|standard|basic>  Set the maximum rendering level\n\
     \t--saves <dir>                       Keep the saves and the settings of the game in <dir>. With no --saves,\n\
     \t                                    a window uses the files of the player, and a run with no window uses\n\
     \t                                    memory\n\
     \t--mcp                               Run as embedded headless MCP server over stdio\n\
     \t--rpc                               Let `phi rpc` control the game (off by default)\n\
     \n\
     RPC Subcommands:\n\
     \tstate | list | export | bloom <v> | saturation <v> | fog <density> | vsync <on|off>\n\
     \tsky gradient | sky <path.mat> [--params '<json>'] | sky-turn <radians>\n\
     \tsky-light <diffuse.ktx2> <specular.ktx2> | sky-light none\n\
     \ttree | set-parent <id> <parent id>|none [--keep-world <true|false>]\n\
     \tmesh-material <id> '<json>'\n\
     \texport-prefab <path.pfb> <instance id>\n\
     \tdisplay | window-mode <windowed|borderless|fullscreen> [--keep]\n\
     \tdisplay-mode <WIDTHxHEIGHT@HERTZ> [--keep] | window-size <WIDTHxHEIGHT> [--keep] | monitor <id> [--keep]\n\
     \t                                    Each one goes back after 15 seconds with no confirm-display or --keep\n\
     \tconfirm-display | revert-display\n\
     \tframe-limit <n> | render-level [level] | render-stats | render-textures | fonts | capture [name.png] [--render-texture <name>]\n\
     \tgraphics | set-graphics <json> | step [n] (default: 1) | mcp-bridge\n\
     \tplay-clip <id> <clip> [--from <file>] [--time <s>] [--speed <x>] [--crossfade <s>] [--loop] [--layer <layer>]\n\
     \tclip-state <id>\n\
     \tset-layer <id> <layer> [--bones <bone,bone>] [--weight <0 to 1>]\n\
     \tstop-layer <id> <layer> [--crossfade <s>]\n\
     \tmarkers <id>\n\
     \tset-markers <id> <clip> '<json>' [--from <file>]\n\
     \tparticles-set <id> [--effect <path>] [--play | --stop] [--tint r,g,b,a] [--seed n] [--despawn-when-done] [--reset]\n\
     \tparticles-emitter <id> <emitter> [--set '<json>'] [--reset]\n\
     \tparticles-clear <id> | particles-burst <id> <emitter> <count> | particles-state <id> | effects\n\
     \tray-cast <2d|3d> --from <x,y[,z]> --direction <x,y[,z]> --max-distance <d> [<filter>]\n\
     \tshape-cast <2d|3d> --shape '<json>' --from <x,y[,z]> --direction <x,y[,z]> --max-distance <d> [<filter>]\n\
     \toverlap <2d|3d> --shape '<json>' --position <x,y[,z]> [<filter>]\n\
     \t                                    <filter> is [--mask <layer,layer>] [--exclude <id,id>] [--include-sensors]\n\
     \tset-body <id> '<json>|null' | set-collider <id> <2d|3d> '<json>|null'\n\
     \tset-character-body <id> '<json>|null' | set-joint <id> '<json>|null'\n\
     \tapply-impulse <id> --impulse <x,y[,z]> [--at <x,y[,z]>] | physics\n\
     \tset-physics [--gravity <x,y,z>] [--gravity-2d <x,y>] [--interpolation <on|off>] [--debug-view <on|off>]\n\
     \tragdoll <id> | start-ragdoll <id> [--strength <0 to 1>] [--from <bone>]\n\
     \tstop-ragdoll <id> [--blend <s>] | set-rig <id> '<json>'\n\
     \tcloth <id> | set-cloth <id> <piece> [--set '<json>'] [--enabled <true|false>] [--reset]\n\
     \taudio-state | audio-play <path> [--bus <name>] [--volume <v>] [--loop] [--fade-in <s>]\n\
     \taudio-stop <id> [--fade <s>] | audio-sound-volume <id> <v> [--seconds <s>] | audio-volume <v>\n\
     \taudio-bus <name> [--volume <v>] [--mute | --unmute] [--seconds <s>] | audio-stop-bus <name> [--fade <s>]\n\
     \tsaves-list | saves-read <file> [--slot <slot>] | saves-delete <file> [--slot <slot>]\n\
     \tsaves-write <file> --version <n> --data '<json>' [--slot <slot>]\n\
     \tsettings-state | settings-set [--text-scale <1 to 2>] [--vibration <0 to 1>] | settings-save | settings-reset\n\
     \tvibration | vibrate (--strength <0 to 1> | --low <0 to 1> --high <0 to 1>) --seconds <s> | stop-vibration";

const TEMPLATE: Flag = Flag::value("--template");
const LIST: Flag = Flag::switch("--list");

/// Reads the arguments of a command. A wrong flag prints its line and exits, with no usage, as an
/// unknown command does.
fn read_arguments(command: &str, flags: &[Flag], parser: &mut Parser) -> Arguments {
    Arguments::read(command, flags, parser).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    })
}

fn print_usage() {
    eprintln!("{USAGE}");
}

fn handle_run(parser: &mut Parser) {
    let args = read_arguments("run", RunArgs::FLAGS, parser);
    let args = RunArgs::parse(&args).unwrap_or_else(|message| {
        eprintln!("{message}");
        std::process::exit(1);
    });
    if let Err(err) = run_project_with_options(&args.project, args.mode, &args.options) {
        eprintln!("Error running project '{}': {err}", args.project.display());
        std::process::exit(1);
    }
}

fn handle_new(parser: &mut Parser) {
    let args = read_arguments("new", &[TEMPLATE, LIST], parser);
    if args.has(LIST) {
        if args.has(TEMPLATE) || !args.values.is_empty() {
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
    let (target, template) = match new_project_args(&args) {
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

fn new_project_args(args: &Arguments) -> Result<(PathBuf, String), String> {
    let target = match args.values.as_slice() {
        [] => return Err("give the folder of the new project".to_owned()),
        [folder] => PathBuf::from(folder),
        _ => return Err("give only one folder".to_owned()),
    };
    let template = args
        .text_of(TEMPLATE)
        .map_err(|error| error.to_string())?
        .unwrap_or(templates::DEFAULT_TEMPLATE);
    Ok((target, template.to_owned()))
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

/// Prints why `phi rpc` refuses its arguments and exits. A line that names the command or the flag
/// needs no usage.
fn refuse_request(error: RpcRequestError) -> ! {
    eprintln!("{error}");
    if !matches!(
        error,
        RpcRequestError::UnknownCommand(_)
            | RpcRequestError::Flag(_)
            | RpcRequestError::CommandFlag(_)
            | RpcRequestError::WrongNumber { .. }
    ) {
        print_usage();
    }
    std::process::exit(1);
}

fn handle_rpc(parser: Parser) {
    let mut line = RpcLine::new(parser);
    let command = line.command().unwrap_or_else(|error| refuse_request(error));
    let Some(command) = command else {
        print_usage();
        std::process::exit(1);
    };
    // No request means the MCP bridge.
    let request = if command == "mcp-bridge" {
        line.read(&command, &[]).and_then(|args| {
            if args.values().is_empty() {
                Ok(None)
            } else {
                Err(RpcRequestError::InvalidArguments)
            }
        })
    } else {
        rpc_command(&command, &mut line).map(Some)
    };
    let request = request.unwrap_or_else(|error| refuse_request(error));

    let session = find_session(line.project()).unwrap_or_else(|err| {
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

fn handle_build(parser: &mut Parser) {
    let args = read_arguments("build", web_build::WebBuildArgs::FLAGS, parser);
    let args = web_build::WebBuildArgs::parse(&args).unwrap_or_else(|message| {
        eprintln!("{message}\nUsage: phi build --web <project_dir> --out <dir>");
        std::process::exit(1);
    });
    if let Err(err) = web_build::build(&args) {
        eprintln!("The web build failed: {err}");
        std::process::exit(1);
    }
}

fn handle_types(parser: &mut Parser) {
    let args = read_arguments("types", TypesArgs::FLAGS, parser);
    let args = TypesArgs::parse(&args).unwrap_or_else(|message| {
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

fn handle_rig(parser: &mut Parser) {
    let args = read_arguments("rig make", rig_make::RigMakeArgs::FLAGS, parser);
    let result = rig_make::RigMakeArgs::parse(&args)
        .map_err(rig_make::RigMakeError::Arguments)
        .and_then(|args| rig_make::run(&args));
    match result {
        Ok(text) => print!("{text}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

fn handle_build_web_engine(parser: &mut Parser) {
    let args = read_arguments("build-web-engine", &[], parser);
    let [out] = args.values.as_slice() else {
        eprintln!("Usage: phi build-web-engine <dir>");
        std::process::exit(1);
    };
    if let Err(err) = web_build::build_engine_files(Path::new(out)) {
        eprintln!("The engine build failed: {err}");
        std::process::exit(1);
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(sub) = args.next() else {
        print_usage();
        std::process::exit(1);
    };
    let sub = text(&sub).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });

    let mut parser = Parser::from_args(args);
    match sub {
        "run" => handle_run(&mut parser),
        "new" => handle_new(&mut parser),
        "rpc" => handle_rpc(parser),
        "build" => handle_build(&mut parser),
        "types" => handle_types(&mut parser),
        "rig" => handle_rig(&mut parser),
        "asset" => {
            let args = read_arguments("asset inspect", asset_inspect::FLAGS, &mut parser);
            if let Err(error) = asset_inspect::run(&args) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        // Not in the usage text, because only scripts/build-web-engine.sh runs it.
        "build-web-engine" => handle_build_web_engine(&mut parser),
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
