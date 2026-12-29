//! Unified `phi` CLI & game runner:
//!   phi run <project_dir> [--screenshot out.png] [--frames N] [--size WxH] [--saves <dir>] [--mcp] [--rpc]
//!   phi new <dir> [--template <name>] | phi new --list
//!   phi rpc [--project <project_dir>] <state|list|export|export-prefab|bloom|saturation|fog|sky|mesh-material|vsync|frame-limit|display|window-mode|display-mode|window-size|monitor|confirm-display|revert-display|graphics|set-graphics|capture|step|play-clip|clip-state|set-layer|stop-layer|markers|set-markers|particles-set|particles-clear|particles-emitter|particles-burst|particles-state|effects|audio-state|audio-play|audio-stop|audio-sound-volume|audio-volume|audio-bus|audio-stop-bus|saves-list|saves-read|saves-write|saves-delete|settings-state|settings-set|settings-save|settings-reset|mcp-bridge>
//!   phi build --web <project_dir> --out <dir>
//!   phi types [<project_dir>] [--check]
//!   phi asset inspect <file> [--json]
//!   phi rig make <prefab> --bones <bones> --layers <layers> --mask <layers> [--node <name>]
//!   phi --version | phi -V

mod animation_rpc;
mod asset_inspect;
mod asset_report_text;
mod audio_rpc;
mod capture_rpc;
mod display_rpc;
mod flags;
mod names_file_error;
mod new_project_error;
mod package_name;
mod particle_rpc;
mod physics_rpc;
mod rig_make;
mod rpc_args;
mod rpc_params;
mod rpc_request_error;
mod saves_rpc;
mod screenshot_size;
mod settings_rpc;
mod templates;
mod types_args;
mod unknown_command;
mod vibration_rpc;
mod web_build;

use std::path::{Path, PathBuf};

use flags::{split_words, value_of, Flags, Word, Words};
use phi_engine::render::RenderPreference;
use phi_engine::{
    check_names_file, run_project_with_options, write_names_file, NamesFileState, RunMode,
    RunOptions, NAMES_FILE,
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
     \tmesh-material <id> '<json>'\n\
     \texport-prefab <path.pfb> <instance id>\n\
     \tdisplay | window-mode <windowed|borderless|fullscreen> [--keep]\n\
     \tdisplay-mode <WIDTHxHEIGHT@HERTZ> [--keep] | window-size <WIDTHxHEIGHT> [--keep] | monitor <id> [--keep]\n\
     \t                                    Each one goes back after 15 seconds with no confirm-display or --keep\n\
     \tconfirm-display | revert-display\n\
     \tframe-limit <n> | render-level [level] | render-stats | render-textures | fonts | capture [name.png] [--render-texture <name>]\n\
     \tgraphics | set-graphics <json> | step <n> | mcp-bridge\n\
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
     \taudio-state | audio-play <path> [--bus <name>] [--volume <v>] [--loop] [--fade-in <s>]\n\
     \taudio-stop <id> [--fade <s>] | audio-sound-volume <id> <v> [--seconds <s>] | audio-volume <v>\n\
     \taudio-bus <name> [--volume <v>] [--mute | --unmute] [--seconds <s>] | audio-stop-bus <name> [--fade <s>]\n\
     \tsaves-list | saves-read <file> [--slot <slot>] | saves-delete <file> [--slot <slot>]\n\
     \tsaves-write <file> --version <n> --data '<json>' [--slot <slot>]\n\
     \tsettings-state | settings-set [--text-scale <1 to 2>] [--vibration <0 to 1>] | settings-save | settings-reset\n\
     \tvibration | vibrate (--strength <0 to 1> | --low <0 to 1> --high <0 to 1>) --seconds <s> | stop-vibration";

const RUN_FLAGS: Flags = Flags {
    values: &[
        "--screenshot",
        "--frames",
        "--size",
        "--render-level",
        "--saves",
    ],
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

fn print_usage() {
    eprintln!("{USAGE}");
}

fn handle_run(args: &[Word]) {
    let Some(&Word::Value(project_dir)) = args.first() else {
        eprintln!("Missing <project_dir>. Example: phi run examples/neon_survivors");
        std::process::exit(1);
    };

    refuse_unknown_flags(RUN_FLAGS.check("run", &args[1..]));
    let mode = run_mode(&args[1..]).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    let level = run_level(&args[1..]).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    let saves = saves_folder(&args[1..]).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    let options = RunOptions { level, saves };
    if let Err(err) = run_project_with_options(project_dir, mode, &options) {
        eprintln!("Error running project '{project_dir}': {err}");
        std::process::exit(1);
    }
}

fn run_level(args: &[Word]) -> Result<Option<RenderPreference>, String> {
    single_value(args, "--render-level", "a value")?
        .map(str::parse::<RenderPreference>)
        .transpose()
        .map_err(|error| error.to_string())
}

fn saves_folder(args: &[Word]) -> Result<Option<PathBuf>, String> {
    let folder = single_value(args, "--saves", "a folder")?.map(PathBuf::from);
    match folder {
        Some(path) if path.exists() && !path.is_dir() => Err(format!(
            "--saves needs a folder, and {} is not a folder",
            path.display()
        )),
        folder => Ok(folder),
    }
}

/// The value of a flag that the user can give one time. `value` names it in the error.
fn single_value<'a>(args: &[Word<'a>], flag: &str, value: &str) -> Result<Option<&'a str>, String> {
    if args
        .iter()
        .filter(|&&word| word == Word::Flag(flag))
        .count()
        > 1
    {
        return Err(format!("give {flag} only one time"));
    }
    value_of(args, flag)
        .map(|given| given.ok_or_else(|| format!("{flag} needs {value}")))
        .transpose()
}

fn run_mode(args: &[Word]) -> Result<RunMode, String> {
    Ok(if args.contains(&Word::Flag("--mcp")) {
        RunMode::McpStdio
    } else if let Some(path) = value_of(args, "--screenshot") {
        let frames = value_of(args, "--frames")
            .flatten()
            .and_then(|frames| frames.parse().ok())
            .unwrap_or(100);
        let size = value_of(args, "--size")
            .map(|size| parse_screenshot_size(size.unwrap_or("")))
            .transpose()?;
        RunMode::Screenshot {
            output_path: PathBuf::from(path.unwrap_or("phi_frame.png")),
            frames,
            size,
        }
    } else if args.contains(&Word::Flag("--rpc")) {
        RunMode::WindowedWithRpc
    } else {
        RunMode::Windowed
    })
}

fn handle_new(args: &[Word]) {
    refuse_unknown_flags(NEW_FLAGS.check("new", args));
    if args.contains(&Word::Flag("--list")) {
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

fn new_project_args(args: &[Word]) -> Result<(PathBuf, String), String> {
    let mut target = None;
    let mut template = None;
    let mut rest = Words::new(args);
    while let Some(word) = rest.next() {
        match word {
            Word::Flag("--template") => {
                let name = rest.value().ok_or("--template needs a name")?;
                if template.replace(name.to_owned()).is_some() {
                    return Err("give --template only one time".to_string());
                }
            }
            Word::Flag(option) => return Err(format!("unknown option {option}")),
            Word::Attached(value) => return Err(format!("{value} follows a flag with no value")),
            Word::Value(folder) => {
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

fn handle_rpc(args: &[Word]) {
    let (project_dir, rest) = split_project(args).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    refuse_unknown_flags(check_rpc_flags(&rest));
    let Some((command, options)) = rest.split_first() else {
        print_usage();
        std::process::exit(1);
    };
    let cmd = command.text();
    // No request means the MCP bridge.
    let request = (cmd != "mcp-bridge").then(|| {
        rpc_command(cmd, options).unwrap_or_else(|error| {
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

fn handle_build(args: &[Word]) {
    refuse_unknown_flags(web_build::WebBuildArgs::FLAGS.check("build", args));
    let args = web_build::WebBuildArgs::parse(args).unwrap_or_else(|message| {
        eprintln!("{message}\nUsage: phi build --web <project_dir> --out <dir>");
        std::process::exit(1);
    });
    if let Err(err) = web_build::build(&args) {
        eprintln!("The web build failed: {err}");
        std::process::exit(1);
    }
}

fn handle_types(args: &[Word]) {
    refuse_unknown_flags(TypesArgs::FLAGS.check("types", args));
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

fn handle_rig(args: &[Word]) {
    refuse_unknown_flags(rig_make::RigMakeArgs::FLAGS.check("rig make", args));
    let result = rig_make::RigMakeArgs::parse(args)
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

fn handle_build_web_engine(args: &[Word]) {
    refuse_unknown_flags(Flags::NONE.check("build-web-engine", args));
    let [Word::Value(out)] = *args else {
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

    let words = split_words(&args[1..]);
    match sub {
        "run" => handle_run(&words),
        "new" => handle_new(&words),
        "rpc" => handle_rpc(&words),
        "build" => handle_build(&words),
        "types" => handle_types(&words),
        "rig" => handle_rig(&words),
        "asset" => {
            refuse_unknown_flags(asset_inspect::FLAGS.check("asset inspect", &words));
            if let Err(error) = asset_inspect::run(&words) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        // Not in the usage text, because only scripts/build-web-engine.sh runs it.
        "build-web-engine" => handle_build_web_engine(&words),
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
        let args = split_words(&["--render-level", "standard"]);
        assert_eq!(run_level(&args), Ok(Some(RenderPreference::Standard)));
        assert_eq!(run_level(&[]), Ok(None));
        assert!(run_level(&split_words(&["--render-level"])).is_err());
        assert!(run_level(&split_words(&["--render-level", "unknown"])).is_err());
    }

    #[test]
    fn a_value_flag_does_not_take_a_flag_as_its_value() {
        let args = split_words(&["--screenshot", "--frames", "3"]);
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
        let mode = run_mode(&[Word::Flag("--rpc")]).unwrap();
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
