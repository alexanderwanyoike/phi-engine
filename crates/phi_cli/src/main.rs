//! Unified `phi` CLI & game runner:
//!   phi run <project_dir> [--screenshot out.png] [--frames N] [--mcp] [--rpc]
//!   phi new <dir> [--3d]
//!   phi rpc [--project <project_dir>] <state|list|export|bloom|saturation|capture|step|mcp-bridge>

mod scaffold;

use std::path::{Path, PathBuf};

use phi_engine::{RunMode, run_project};
use phi_mcp::McpProxy;
use phi_rpc::{RpcClient, RpcSession};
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
         \tstate | list | export | bloom <v> | saturation <v> | capture <path> | step <n> | mcp-bridge"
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

fn handle_rpc(args: &[String]) {
    let mut project_dir = Path::new(".");
    let mut idx = 0usize;
    if args.get(idx).map(String::as_str) == Some("--project") {
        if let Some(val) = args.get(idx + 1) {
            project_dir = Path::new(val);
            idx += 2;
        }
    }
    let Some(cmd) = args.get(idx).map(String::as_str) else {
        print_usage();
        std::process::exit(1);
    };

    let session = match RpcSession::load(project_dir) {
        Ok(session) => session,
        Err(err) => {
            eprintln!(
                "Found no RPC session in {}: {err}\nStart the game with: phi run <project_dir> --rpc",
                project_dir.display()
            );
            std::process::exit(1);
        }
    };

    if cmd == "mcp-bridge" {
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
    }

    let mut client = match RpcClient::connect(&session) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to connect to the game at {}: {err}", session.addr);
            std::process::exit(1);
        }
    };

    let response = match cmd {
        "state" => client.call("engine.state", json!({})),
        "list" => client.call("scene.list", json!({})),
        "export" => client.call("scene.export", json!({})),
        "bloom" => {
            let val: f32 = args
                .get(idx + 1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.55);
            client.call("render.post_process", json!({ "bloom_intensity": val }))
        }
        "saturation" => {
            let val: f32 = args
                .get(idx + 1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1.25);
            client.call("render.post_process", json!({ "saturation": val }))
        }
        "capture" => {
            let path = args
                .get(idx + 1)
                .cloned()
                .unwrap_or_else(|| "/tmp/phi_live.png".to_string());
            client.call("render.capture", json!({ "output_path": path }))
        }
        "step" => {
            let count: u32 = args.get(idx + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
            client.call("playtest.step", json!({ "count": count }))
        }
        _ => {
            print_usage();
            std::process::exit(1);
        }
    };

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
}
