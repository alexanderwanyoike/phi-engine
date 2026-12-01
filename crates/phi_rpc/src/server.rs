use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use phi_core::App;
use serde_json::Value;

use crate::dispatch::RpcDispatcher;
use crate::protocol::{RpcRequest, RpcResponse};

struct PendingCall {
    request: RpcRequest,
    reply_tx: Sender<RpcResponse>,
}

/// Live local TCP JSON-RPC 2.0 server that can run alongside a windowed game or headless server.
///
/// Incoming requests are received on lightweight I/O threads and drained synchronously on the
/// engine's main loop via `poll(&mut app)` so `World` never needs coarse locking.
pub struct RpcTcpServer {
    local_addr: SocketAddr,
    rx: Receiver<PendingCall>,
    dispatcher: RpcDispatcher,
}

impl RpcTcpServer {
    pub fn bind(addr: &str) -> std::io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        let local_addr = listener.local_addr()?;
        let (tx, rx) = mpsc::channel::<PendingCall>();

        thread::Builder::new()
            .name("phi-rpc-accept".to_string())
            .spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else {
                        break;
                    };
                    let conn_tx = tx.clone();
                    let _ = thread::Builder::new()
                        .name("phi-rpc-client".to_string())
                        .spawn(move || handle_client(stream, conn_tx));
                }
            })?;

        tracing::info!(%local_addr, "Phi live JSON-RPC server listening");
        Ok(Self {
            local_addr,
            rx,
            dispatcher: RpcDispatcher::default(),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Drains all pending RPC calls and executes them directly against `app`.
    pub fn poll(&mut self, app: &mut App) {
        while let Ok(call) = self.rx.try_recv() {
            let id = call.request.id.unwrap_or(Value::Null);
            let resp = match self
                .dispatcher
                .dispatch(app, &call.request.method, call.request.params)
            {
                Ok(val) => RpcResponse::ok(id, val),
                Err(msg) => RpcResponse::err(id, -32000, msg),
            };
            let _ = call.reply_tx.send(resp);
        }
    }
}

fn handle_client(stream: TcpStream, tx: Sender<PendingCall>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: RpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(err) => {
                let resp = RpcResponse::err(Value::Null, -32700, format!("parse error: {err}"));
                let _ = writeln!(writer, "{}", serde_json::to_string(&resp).unwrap_or_default());
                let _ = writer.flush();
                // An HTTP request contains invalid lines before its body. Do not read the body.
                break;
            }
        };

        let (reply_tx, reply_rx) = mpsc::channel();
        if tx
            .send(PendingCall {
                request: req,
                reply_tx,
            })
            .is_err()
        {
            break;
        }

        if let Ok(resp) = reply_rx.recv() {
            if let Ok(json_line) = serde_json::to_string(&resp) {
                if writeln!(writer, "{json_line}").is_err() {
                    break;
                }
                let _ = writer.flush();
            }
        }
    }
}
