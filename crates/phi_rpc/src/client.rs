use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::{Value, json};
use thiserror::Error;

use crate::protocol::{AUTHENTICATE_METHOD, RpcRequest, RpcResponse};
use crate::session::RpcSession;

/// A different program can use the port of an old session, and it may never answer.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
const AUTHENTICATION_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Error)]
pub enum RpcClientError {
    #[error("failed to connect or communicate over TCP: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid JSON-RPC payload: {0}")]
    Codec(#[from] serde_json::Error),
    #[error("RPC server returned error ({code}): {message}")]
    Remote { code: i32, message: String },
    #[error("RPC server closed connection before responding")]
    Closed,
}

/// Lightweight synchronous JSON-RPC 2.0 client for connecting `phi_mcp`, `phi_cli`,
/// or test harnesses to a live running Phi Engine instance over local TCP.
pub struct RpcClient {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    next_id: u64,
}

impl RpcClient {
    pub fn connect(session: &RpcSession) -> Result<Self, RpcClientError> {
        // The session file could come from a different person. The token must stay here.
        if !session.addr.ip().is_loopback() {
            let message = format!("{} is not a loopback address", session.addr);
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, message).into());
        }
        let stream = TcpStream::connect_timeout(&session.addr, CONNECT_TIMEOUT)?;
        stream.set_read_timeout(Some(AUTHENTICATION_TIMEOUT))?;
        let writer = stream.try_clone()?;
        let mut client = Self {
            reader: BufReader::new(stream),
            writer,
            next_id: 1,
        };
        client.call(AUTHENTICATE_METHOD, json!({ "token": session.token }))?;
        client.writer.set_read_timeout(None)?;
        Ok(client)
    }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, RpcClientError> {
        let id = self.next_id;
        self.next_id += 1;

        let req = RpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(id)),
            method: method.to_string(),
            params,
        };
        let encoded = serde_json::to_string(&req)?;
        writeln!(self.writer, "{encoded}")?;
        self.writer.flush()?;

        let mut line = String::new();
        let bytes = self.reader.read_line(&mut line)?;
        if bytes == 0 {
            return Err(RpcClientError::Closed);
        }
        let resp: RpcResponse = serde_json::from_str(&line)?;
        if let Some(err) = resp.error {
            return Err(RpcClientError::Remote {
                code: err.code,
                message: err.message,
            });
        }
        Ok(resp.result.unwrap_or(Value::Null))
    }
}
