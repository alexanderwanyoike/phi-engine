//! Socket-based multiplayer netcode plugin for LAN discovery and headless dedicated servers
//! (UDP on desktop; trait-abstracted for WebTransport/WebSocket on WebAssembly).

mod protocol;
mod session;
mod transport;

pub use protocol::{NetMessage, ReplicatedEntity, PROTOCOL_VERSION};
pub use session::{ConnectedClient, NetClient, NetServer};
#[cfg(not(target_arch = "wasm32"))]
pub use transport::UdpTransport;
pub use transport::{NetError, NetTransport};

#[cfg(not(target_arch = "wasm32"))]
use phi_core::{App, Plugin, Stage, Time};

/// Plugin turning any headless `phi_core::App` into an authoritative UDP dedicated server.
#[cfg(not(target_arch = "wasm32"))]
pub struct NetServerPlugin {
    pub bind_addr: String,
    pub server_name: String,
    pub max_players: u16,
}

#[cfg(not(target_arch = "wasm32"))]
impl Plugin for NetServerPlugin {
    fn name(&self) -> &'static str {
        "phi_net_server"
    }

    fn build(&self, app: &mut App) {
        match UdpTransport::bind(&self.bind_addr) {
            Ok(transport) => {
                let server = NetServer::new(transport, self.server_name.clone(), self.max_players);
                tracing::info!(addr = %self.bind_addr, "Phi UDP dedicated server listening");
                app.insert_resource(server);
                app.add_system(Stage::FixedUpdate, |world| {
                    let dt = world
                        .get_resource::<Time>()
                        .map(|t| t.fixed_dt)
                        .unwrap_or(1.0 / 60.0);
                    if let Some(server) = world.get_resource_mut::<NetServer<UdpTransport>>() {
                        if let Err(err) = server.step(dt) {
                            tracing::warn!(%err, "NetServer step error");
                        }
                    }
                });
            }
            Err(err) => {
                tracing::error!(%err, addr = %self.bind_addr, "Failed to bind Phi UDP server");
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn localhost_udp_server_syncs_two_clients_and_lan_discovery() {
        let srv_transport = UdpTransport::bind("127.0.0.1:0").unwrap();
        let mut server = NetServer::new(srv_transport, "Phi Arena LAN", 8);
        let server_addr = server.local_addr().unwrap();

        // LAN discovery probe
        let probe = UdpTransport::bind("127.0.0.1:0").unwrap();
        probe
            .send_to(&NetMessage::LanDiscover, server_addr)
            .unwrap();
        server.step(1.0 / 60.0).unwrap();
        let (reply, _) = probe.try_recv().unwrap().expect("LAN announce reply");
        assert!(matches!(
            reply,
            NetMessage::LanAnnounce {
                ref server_name,
                max_players: 8,
                ..
            } if server_name == "Phi Arena LAN"
        ));

        // Two clients connect, send movement input, and receive authoritative snapshots
        let mut c1 = NetClient::new(UdpTransport::bind("127.0.0.1:0").unwrap(), server_addr);
        let mut c2 = NetClient::new(UdpTransport::bind("127.0.0.1:0").unwrap(), server_addr);
        c1.send_hello("Alice").unwrap();
        c2.send_hello("Bob").unwrap();

        server.step(1.0 / 60.0).unwrap();
        c1.poll().unwrap();
        c2.poll().unwrap();
        assert!(c1.client_id.is_some());
        assert!(c2.client_id.is_some());
        assert_eq!(server.client_count(), 2);

        c1.send_input(1.0, 0.0, true, false).unwrap();
        c2.send_input(0.0, -1.0, false, true).unwrap();
        for _ in 0..10 {
            server.step(0.1).unwrap();
        }
        c1.poll().unwrap();
        c2.poll().unwrap();
        assert_eq!(c1.latest_entities.len(), 2);
        assert_eq!(c2.latest_entities.len(), 2);

        let alice = c1
            .latest_entities
            .iter()
            .find(|e| e.owner_client == c1.client_id)
            .unwrap();
        assert!(
            alice.x > 5.0,
            "expected authoritative x movement, got {}",
            alice.x
        );
    }
}
