//! Native JSON-RPC 2.0 wire protocol for Phi Engine over local TCP.
//!
//! All live inspection, scene editing, bloom/color tuning, viewport captures, and
//! deterministic playtesting flow through `phi_rpc`. `phi_mcp` and `phi_cli` are
//! thin adapters layered cleanly on top of this crate.

mod client;
mod data_folder;
mod dispatch;
mod game_lock;
mod line_reader;
mod project_folder;
mod protocol;
mod server;
mod session;
mod token;

pub use client::{RpcClient, RpcClientError};
pub use dispatch::RpcDispatcher;
pub use game_lock::GameLock;
pub use project_folder::ProjectFolder;
pub use protocol::{RpcErrorObject, RpcRequest, RpcResponse, AUTHENTICATE_METHOD};
pub use server::RpcTcpServer;
pub use session::RpcSession;
pub use token::RpcToken;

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
}
