use serde::{Deserialize, Serialize};

/// Wire protocol version checked during client-server handshake.
pub const PROTOCOL_VERSION: u32 = 1;

/// Compact replicated entity state sent inside authoritative server snapshots.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplicatedEntity {
    pub net_id: u64,
    pub owner_client: Option<u32>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rotation: f32,
}

/// Top-level network messages exchanged between Phi clients and dedicated/LAN servers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NetMessage {
    ClientHello {
        protocol_version: u32,
        player_name: String,
    },
    ServerWelcome {
        client_id: u32,
        tick_rate_hz: u32,
    },
    PlayerInput {
        client_id: u32,
        sequence: u32,
        move_x: f32,
        move_y: f32,
        fire: bool,
        dash: bool,
    },
    WorldSnapshot {
        server_tick: u64,
        entities: Vec<ReplicatedEntity>,
    },
    LanDiscover,
    LanAnnounce {
        server_name: String,
        game_port: u16,
        player_count: u16,
        max_players: u16,
    },
}

impl NetMessage {
    pub fn encode(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}
