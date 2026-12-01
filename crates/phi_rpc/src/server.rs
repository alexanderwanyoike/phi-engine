use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use phi_core::App;
use serde_json::{Value, json};

use crate::dispatch::RpcDispatcher;
use crate::protocol::{AUTHENTICATE_METHOD, RpcRequest, RpcResponse};
use crate::session::RpcSession;
use crate::token::RpcToken;

/// These limits prevent a client without the token from using much memory or time.
const MAX_AUTHENTICATION_BYTES: u64 = 1024;
const AUTHENTICATION_TIMEOUT: Duration = Duration::from_secs(5);

struct PendingCall {
    request: RpcRequest,
    reply_tx: Sender<RpcResponse>,
}

/// Live local TCP JSON-RPC 2.0 server that can run alongside a windowed game or headless server.
///
/// Incoming requests are received on lightweight I/O threads and drained synchronously on the
/// engine's main loop via `poll(&mut app)` so `World` never needs coarse locking.
pub struct RpcTcpServer {
    session: RpcSession,
    rx: Receiver<PendingCall>,
    dispatcher: RpcDispatcher,
}

impl RpcTcpServer {
    /// Starts a server on a free port that only this computer can use.
    pub fn start() -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let session = RpcSession {
            addr: listener.local_addr()?,
            token: RpcToken::generate()?,
        };
        let token = session.token.clone();
        let (tx, rx) = mpsc::channel::<PendingCall>();

        thread::Builder::new()
            .name("phi-rpc-accept".to_string())
            .spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else {
                        break;
                    };
                    let conn_tx = tx.clone();
                    let token = token.clone();
                    let _ = thread::Builder::new()
                        .name("phi-rpc-client".to_string())
                        .spawn(move || handle_client(stream, &token, conn_tx));
                }
            })?;

        tracing::info!(addr = %session.addr, "Phi live JSON-RPC server listening");
        Ok(Self {
            session,
            rx,
            dispatcher: RpcDispatcher::default(),
        })
    }

    pub fn session(&self) -> &RpcSession {
        &self.session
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

fn send(writer: &mut TcpStream, response: &RpcResponse) -> io::Result<()> {
    writeln!(writer, "{}", serde_json::to_string(response)?)
}

/// Reads the first request, and returns true only if it has the correct token.
fn authenticate(
    reader: &mut BufReader<TcpStream>,
    writer: &mut TcpStream,
    token: &RpcToken,
) -> io::Result<bool> {
    reader
        .get_ref()
        .set_read_timeout(Some(AUTHENTICATION_TIMEOUT))?;
    let mut line = String::new();
    reader
        .by_ref()
        .take(MAX_AUTHENTICATION_BYTES)
        .read_line(&mut line)?;
    reader.get_ref().set_read_timeout(None)?;

    let request = serde_json::from_str::<RpcRequest>(&line).ok();
    let accepted = request.filter(|request| {
        request.method == AUTHENTICATE_METHOD
            && request.params["token"]
                .as_str()
                .is_some_and(|candidate| token.matches(candidate))
    });
    let Some(request) = accepted else {
        let message = "the first request must authenticate with the token of this session";
        send(writer, &RpcResponse::err(Value::Null, -32001, message))?;
        return Ok(false);
    };
    let id = request.id.unwrap_or(Value::Null);
    send(writer, &RpcResponse::ok(id, json!({ "authenticated": true })))?;
    Ok(true)
}

fn handle_client(stream: TcpStream, token: &RpcToken, tx: Sender<PendingCall>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    if !authenticate(&mut reader, &mut writer, token).unwrap_or(false) {
        return;
    }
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
                let _ = send(&mut writer, &resp);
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
            if send(&mut writer, &resp).is_err() {
                break;
            }
        }
    }
}
