use std::collections::HashMap;
use std::net::SocketAddr;

use crate::protocol::{NetMessage, ReplicatedEntity, PROTOCOL_VERSION};
use crate::transport::{NetError, NetTransport};

#[derive(Debug, Clone)]
pub struct ConnectedClient {
    pub client_id: u32,
    pub player_name: String,
    pub addr: SocketAddr,
    pub last_sequence: u32,
    pub move_x: f32,
    pub move_y: f32,
    pub fire: bool,
    pub dash: bool,
    pub x: f32,
    pub y: f32,
}

/// Authoritative headless dedicated/LAN game server state.
pub struct NetServer<T: NetTransport> {
    transport: T,
    server_name: String,
    tick_rate_hz: u32,
    max_players: u16,
    next_client_id: u32,
    server_tick: u64,
    clients: HashMap<SocketAddr, ConnectedClient>,
}

impl<T: NetTransport> NetServer<T> {
    pub fn new(transport: T, server_name: impl Into<String>, max_players: u16) -> Self {
        Self {
            transport,
            server_name: server_name.into(),
            tick_rate_hz: 60,
            max_players,
            next_client_id: 1,
            server_tick: 0,
            clients: HashMap::new(),
        }
    }

    pub fn local_addr(&self) -> Result<SocketAddr, NetError> {
        self.transport.local_addr()
    }

    pub fn client_count(&self) -> usize {
        self.clients.len()
    }

    pub fn clients(&self) -> impl Iterator<Item = &ConnectedClient> {
        self.clients.values()
    }

    /// Polls incoming client packets, updates authoritative state, and broadcasts a world snapshot.
    pub fn step(&mut self, dt: f32) -> Result<(), NetError> {
        while let Some((msg, from)) = self.transport.try_recv()? {
            match msg {
                NetMessage::ClientHello {
                    protocol_version,
                    player_name,
                } => {
                    if protocol_version != PROTOCOL_VERSION {
                        tracing::warn!(%from, protocol_version, "Rejected client with mismatched protocol version");
                        continue;
                    }
                    if self.clients.len() >= self.max_players as usize
                        && !self.clients.contains_key(&from)
                    {
                        continue;
                    }
                    let client = self.clients.entry(from).or_insert_with(|| {
                        let id = self.next_client_id;
                        self.next_client_id += 1;
                        ConnectedClient {
                            client_id: id,
                            player_name: player_name.clone(),
                            addr: from,
                            last_sequence: 0,
                            move_x: 0.0,
                            move_y: 0.0,
                            fire: false,
                            dash: false,
                            x: 0.0,
                            y: 0.0,
                        }
                    });
                    let welcome = NetMessage::ServerWelcome {
                        client_id: client.client_id,
                        tick_rate_hz: self.tick_rate_hz,
                    };
                    self.transport.send_to(&welcome, from)?;
                }
                NetMessage::PlayerInput {
                    sequence,
                    move_x,
                    move_y,
                    fire,
                    dash,
                    ..
                } => {
                    if let Some(c) = self.clients.get_mut(&from) {
                        if sequence >= c.last_sequence {
                            c.last_sequence = sequence;
                            c.move_x = move_x.clamp(-1.0, 1.0);
                            c.move_y = move_y.clamp(-1.0, 1.0);
                            c.fire = fire;
                            c.dash = dash;
                        }
                    }
                }
                NetMessage::LanDiscover => {
                    let port = self.transport.local_addr()?.port();
                    let announce = NetMessage::LanAnnounce {
                        server_name: self.server_name.clone(),
                        game_port: port,
                        player_count: self.clients.len() as u16,
                        max_players: self.max_players,
                    };
                    self.transport.send_to(&announce, from)?;
                }
                _ => {}
            }
        }

        // Advance authoritative player positions
        self.server_tick += 1;
        let speed = 8.0;
        for c in self.clients.values_mut() {
            c.x += c.move_x * speed * dt;
            c.y += c.move_y * speed * dt;
        }

        // Broadcast authoritative snapshot to all connected peers
        if !self.clients.is_empty() {
            let entities: Vec<ReplicatedEntity> = self
                .clients
                .values()
                .map(|c| ReplicatedEntity {
                    net_id: c.client_id as u64,
                    owner_client: Some(c.client_id),
                    x: c.x,
                    y: c.y,
                    z: 0.0,
                    rotation: c.move_y.atan2(c.move_x),
                })
                .collect();
            let snap = NetMessage::WorldSnapshot {
                server_tick: self.server_tick,
                entities,
            };
            let addrs: Vec<SocketAddr> = self.clients.keys().copied().collect();
            for addr in addrs {
                self.transport.send_to(&snap, addr)?;
            }
        }

        Ok(())
    }
}

/// Networked game client connecting to a LAN or dedicated Phi server.
pub struct NetClient<T: NetTransport> {
    transport: T,
    server_addr: SocketAddr,
    pub client_id: Option<u32>,
    pub latest_tick: u64,
    pub latest_entities: Vec<ReplicatedEntity>,
    sequence: u32,
}

impl<T: NetTransport> NetClient<T> {
    pub fn new(transport: T, server_addr: SocketAddr) -> Self {
        Self {
            transport,
            server_addr,
            client_id: None,
            latest_tick: 0,
            latest_entities: Vec::new(),
            sequence: 0,
        }
    }

    pub fn send_hello(&self, player_name: impl Into<String>) -> Result<(), NetError> {
        self.transport.send_to(
            &NetMessage::ClientHello {
                protocol_version: PROTOCOL_VERSION,
                player_name: player_name.into(),
            },
            self.server_addr,
        )
    }

    pub fn send_input(
        &mut self,
        move_x: f32,
        move_y: f32,
        fire: bool,
        dash: bool,
    ) -> Result<(), NetError> {
        let Some(client_id) = self.client_id else {
            return Ok(());
        };
        self.sequence = self.sequence.wrapping_add(1);
        self.transport.send_to(
            &NetMessage::PlayerInput {
                client_id,
                sequence: self.sequence,
                move_x,
                move_y,
                fire,
                dash,
            },
            self.server_addr,
        )
    }

    pub fn poll(&mut self) -> Result<(), NetError> {
        while let Some((msg, _from)) = self.transport.try_recv()? {
            match msg {
                NetMessage::ServerWelcome { client_id, .. } => {
                    self.client_id = Some(client_id);
                }
                NetMessage::WorldSnapshot {
                    server_tick,
                    entities,
                } if server_tick >= self.latest_tick => {
                    self.latest_tick = server_tick;
                    self.latest_entities = entities;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
