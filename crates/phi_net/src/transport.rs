use std::net::SocketAddr;

use thiserror::Error;

use crate::protocol::NetMessage;

#[derive(Debug, Error)]
pub enum NetError {
    #[error("network I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("packet codec error: {0}")]
    Codec(#[from] serde_json::Error),
    #[error("invalid socket address: {0}")]
    Addr(#[from] std::net::AddrParseError),
}

/// Platform-agnostic datagram transport trait.
///
/// Desktop (Windows/macOS/Linux) uses `UdpTransport`; WebAssembly plugs in a
/// WebTransport / WebSocket implementation of this exact trait.
pub trait NetTransport {
    fn local_addr(&self) -> Result<SocketAddr, NetError>;
    fn send_to(&self, msg: &NetMessage, target: SocketAddr) -> Result<(), NetError>;
    fn try_recv(&self) -> Result<Option<(NetMessage, SocketAddr)>, NetError>;
}

#[cfg(not(target_arch = "wasm32"))]
pub struct UdpTransport {
    socket: std::net::UdpSocket,
}

#[cfg(not(target_arch = "wasm32"))]
impl UdpTransport {
    pub fn bind(addr: &str) -> Result<Self, NetError> {
        let socket = std::net::UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket })
    }

    pub fn enable_broadcast(&self) -> Result<(), NetError> {
        self.socket.set_broadcast(true)?;
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl NetTransport for UdpTransport {
    fn local_addr(&self) -> Result<SocketAddr, NetError> {
        Ok(self.socket.local_addr()?)
    }

    fn send_to(&self, msg: &NetMessage, target: SocketAddr) -> Result<(), NetError> {
        let bytes = msg.encode()?;
        self.socket.send_to(&bytes, target)?;
        Ok(())
    }

    fn try_recv(&self) -> Result<Option<(NetMessage, SocketAddr)>, NetError> {
        let mut buf = [0u8; 65_507];
        match self.socket.recv_from(&mut buf) {
            Ok((len, addr)) => {
                let msg = NetMessage::decode(&buf[..len])?;
                Ok(Some((msg, addr)))
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(err) => Err(NetError::Io(err)),
        }
    }
}
