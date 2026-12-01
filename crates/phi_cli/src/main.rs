//! Command-line tool and MCP-to-RPC proxy for live running Phi Engine instances.
//!
//! Examples:
//!   phi_cli state
//!   phi_cli list
//!   phi_cli bloom 0.85
//!   phi_cli saturation 1.35
//!   phi_cli capture /tmp/live_frame.png
//!   phi_cli step 60
//!   phi_cli mcp-bridge            # Bridges stdio MCP directly to a live windowed game's RPC port

use phi_mcp::McpProxy;
use phi_rpc::{DEFAULT_RPC_ADDR, RpcClient};
use serde_json::json;

fn print_usage() {
    eprintln!(
        "Phi Engine CLI (RPC-first control & MCP bridge)\n\
         \n\
         Usage:\n\
         \tphi_cli [--addr 127.0.0.1:7742] <command> [args...]\n\
         \n\
         Commands:\n\
         \tstate                     Inspect live engine state, cameras & post-processing\n\
         \tlist                      List all active 2D/3D entities\n\
         \texport                    Export full scene JSON document\n\
         \tbloom <intensity>         Set live HDR bloom intensity (e.g., 0.75)\n\
         \tsaturation <multiplier>   Set live color saturation (e.g., 1.35)\n\
         \tcapture <path.png>        Render & save a live viewport PNG\n\
         \tstep <frames>             Advance deterministic simulation by N frames\n\
         \tmcp-bridge                Run stdio MCP adapter proxying to live TCP RPC server"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        std::process::exit(1);
    }

    let mut addr = DEFAULT_RPC_ADDR.to_string();
    let mut idx = 0usize;
    if args.get(idx).map(String::as_str) == Some("--addr") {
        if let Some(val) = args.get(idx + 1) {
            addr = val.clone();
            idx += 2;
        }
    }

    let Some(cmd) = args.get(idx).map(String::as_str) else {
        print_usage();
        std::process::exit(1);
    };

    if cmd == "mcp-bridge" {
        match McpProxy::connect(&addr) {
            Ok(mut proxy) => {
                if let Err(err) = proxy.run_stdio() {
                    eprintln!("MCP bridge error: {err}");
                    std::process::exit(1);
                }
            }
            Err(err) => {
                eprintln!("Failed to connect to Phi RPC server at {addr}: {err}");
                std::process::exit(1);
            }
        }
        return;
    }

    let mut client = match RpcClient::connect(&addr) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to connect to Phi RPC server at {addr}: {err}");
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
                .unwrap_or(0.65);
            client.call("render.post_process", json!({ "bloom_intensity": val }))
        }
        "saturation" => {
            let val: f32 = args
                .get(idx + 1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1.3);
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
