//! Native JSON-RPC 2.0 wire protocol for Phi Engine over local TCP.
//!
//! All live inspection, scene editing, bloom/color tuning, viewport captures, and
//! deterministic playtesting flow through `phi_rpc`. `phi_mcp` and `phi_cli` are
//! thin adapters layered cleanly on top of this crate.

mod animation;
mod animation_tool_schemas;
mod audio;
mod audio_tool_schemas;
mod capture_renderer;
mod client;
mod cloth;
mod cloth_tool_schemas;
mod current_storage;
mod data_folder;
mod dispatch;
mod display_answer;
mod display_state;
mod display_tool_schemas;
mod environment_state;
mod game_lock;
mod graphics_status;
mod line_reader;
mod line_writer;
mod particle_effects;
mod particle_tool_schemas;
mod particles;
mod physics;
mod physics_tool_schemas;
mod prefab_export;
mod project_folder;
mod protocol;
mod ragdoll;
mod ragdoll_tool_schemas;
mod request_line;
mod save_entry;
mod save_tool_schemas;
mod saves;
#[cfg(not(target_arch = "wasm32"))]
mod scene_assets;
mod server;
mod session;
mod set_display_params;
mod settings;
mod settings_answer;
mod settings_tool_schemas;
mod token;
mod tool_registry;
mod tool_schemas;
mod tree;
mod tree_tool_schemas;
mod typed_params;
mod ui;
mod vibrate_params;
mod vibration;
mod vibration_answer;
mod vibration_tool_schemas;

pub use client::{RpcClient, RpcClientError};
pub use dispatch::RpcDispatcher;
pub use game_lock::GameLock;
pub use project_folder::ProjectFolder;
pub use protocol::{RpcErrorObject, RpcRequest, RpcResponse, AUTHENTICATE_METHOD, INVALID_PARAMS};
pub use request_line::{refusal, Refusal};
pub use server::RpcTcpServer;
pub use session::RpcSession;
pub use token::RpcToken;
pub use tool_registry::{map_tool_to_rpc_method, tool_definitions, validate_rpc_params};
pub use vibrate_params::VibrateParams;

#[cfg(test)]
mod tests {
    use super::*;
    use phi_core::App;
    use phi_input::InputPlugin;
    use phi_scene::ScenePlugin;
    use serde_json::json;

    #[test]
    fn tcp_rpc_server_handles_live_client_requests() {
        let mut app = App::new();
        app.add_plugin(ScenePlugin)
            .add_plugin(InputPlugin::default());
        let mut server = RpcTcpServer::start(RpcDispatcher::new(
            320,
            180,
            // This test saves no capture.
            ProjectFolder::new(std::env::temp_dir()),
        ))
        .unwrap();
        let session = server.session().clone();

        let client_handle = std::thread::spawn(move || {
            let mut client = RpcClient::connect(&session).unwrap();
            let spawned = client
                .call(
                    "scene.spawn3d",
                    json!({
                        "name": "rpc_obelisk",
                        "position": [0.0, 1.5, 0.0],
                        "scale": [1.0, 3.0, 1.0],
                        "shape": "cube",
                        "albedo": [0.1, 0.9, 1.0, 1.0],
                        "emissive_strength": 2.5
                    }),
                )
                .unwrap();
            assert_eq!(spawned["kind"], "spawned");

            let state = client.call("engine.state", json!({})).unwrap();
            assert_eq!(state["entity_count"], 1);
        });

        while !client_handle.is_finished() {
            server.poll(&mut app);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        client_handle.join().unwrap();
        assert_eq!(app.world.entity_count(), 1);
    }

    #[test]
    fn a_request_wakes_the_game_that_waits_for_it() {
        // A hidden game window draws no frames, so it polls the server only when a request wakes it.
        let mut app = App::new();
        let mut server = RpcTcpServer::start(RpcDispatcher::new(
            64,
            64,
            ProjectFolder::new(std::env::temp_dir()),
        ))
        .unwrap();
        let (woken_tx, woken_rx) = std::sync::mpsc::channel();
        server.wake_on_request(move || woken_tx.send(()).unwrap());
        let session = server.session().clone();

        let client = std::thread::spawn(move || {
            let mut client = RpcClient::connect(&session).unwrap();
            client.call("engine.state", json!({})).unwrap()
        });

        woken_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("the request did not wake the game");
        server.poll(&mut app);
        assert_eq!(client.join().unwrap()["entity_count"], 0);
    }
}
