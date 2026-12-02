//! Unified `phi` CLI & game runner:
//!   phi run <project_dir> [--screenshot out.png] [--frames N] [--mcp] [--rpc]
//!   phi new <dir> [--3d]
//!   phi rpc [--project <project_dir>] <state|list|export|bloom|saturation|capture|step|mcp-bridge>

mod scaffold;

use std::path::{Path, PathBuf};

use phi_engine::{run_project, RunMode};
use phi_mcp::McpProxy;
use phi_rpc::{GameLock, RpcClient, RpcSession};
use serde_json::json;

fn print_usage() {
    eprintln!(
        "Phi Engine CLI\n\
         \n\
         Usage:\n\
         \tphi run <project_dir> [options]     Run a Phi game project (phi.toml)\n\
         \tphi new <dir> [--3d]                Scaffold a new 2D or 3D Phi game project\n\
         \tphi rpc [--project <dir>] <cmd>     Control a game that uses --rpc (default: this directory)\n\
         \n\
         Run Options:\n\
         \t--screenshot <path.png>             Render a headless GPU frame and exit\n\
         \t--frames <N>                        Simulation frames before screenshot (default: 100)\n\
         \t--mcp                               Run as embedded headless MCP server over stdio\n\
         \t--rpc                               Let `phi rpc` control the game (off by default)\n\
         \n\
         RPC Subcommands:\n\
         \tstate | list | export | bloom <v> | saturation <v> | capture [name.png] | step <n> | mcp-bridge"
    );
}

fn handle_run(args: &[String]) {
    let Some(project_dir) = args.first() else {
        eprintln!("Missing <project_dir>. Example: phi run examples/neon_survivors");
        std::process::exit(1);
    };

    if let Err(err) = run_project(project_dir, run_mode(&args[1..])) {
        eprintln!("Error running project '{project_dir}': {err}");
        std::process::exit(1);
    }
}

fn run_mode(args: &[String]) -> RunMode {
    if args.iter().any(|a| a == "--mcp") {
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
        RunMode::Screenshot {
            output_path,
            frames,
        }
    } else {
        RunMode::Windowed {
            rpc: args.iter().any(|a| a == "--rpc"),
        }
    }
}

fn handle_new(args: &[String]) {
    let Some(target) = args.first() else {
        eprintln!("Missing target directory. Example: phi new my_game [--3d]");
        std::process::exit(1);
    };
    let is_3d = args.iter().any(|a| a == "--3d");
    let target_path = PathBuf::from(target);
    let sdk_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|root| root.join("sdk"))
        .unwrap_or_else(|| PathBuf::from("sdk"));

    match scaffold::create_project(&target_path, is_3d, &sdk_path.to_string_lossy()) {
        Ok(()) => {
            println!(
                "Created {} Phi project at {}\nRun it with: phi run {}",
                if is_3d { "3D" } else { "2D" },
                target_path.display(),
                target_path.display()
            );
        }
        Err(err) => {
            eprintln!("Failed to scaffold project: {err}");
            std::process::exit(1);
        }
    }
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
fn rpc_request(cmd: &str, arg: Option<&str>) -> Option<(&'static str, serde_json::Value)> {
    let number = |default: f32| arg.and_then(|s| s.parse::<f32>().ok()).unwrap_or(default);
    Some(match cmd {
        "state" => ("engine.state", json!({})),
        "list" => ("scene.list", json!({})),
        "export" => ("scene.export", json!({})),
        "bloom" => (
            "render.post_process",
            json!({ "bloom_intensity": number(0.55) }),
        ),
        "saturation" => ("render.post_process", json!({ "saturation": number(1.25) })),
        // Without a name, the server uses its default name.
        "capture" => (
            "render.capture",
            arg.map_or(json!({}), |name| json!({ "file_name": name })),
        ),
        "step" => {
            let count: u32 = arg.and_then(|s| s.parse().ok()).unwrap_or(1);
            ("playtest.step", json!({ "count": count }))
        }
        _ => return None,
    })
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
        rpc_request(cmd, rest.get(1).copied()).unwrap_or_else(|| {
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
    fn a_normal_run_does_not_open_a_port() {
        let mode = run_mode(&[]);
        assert!(matches!(mode, RunMode::Windowed { rpc: false }), "{mode:?}");
        let mode = RunMode::default();
        assert!(matches!(mode, RunMode::Windowed { rpc: false }), "{mode:?}");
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
